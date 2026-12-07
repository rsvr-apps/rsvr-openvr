//! A fake SteamVR for tests and headset-free development (`mock` feature).
//!
//! It plugs in below the safe layer, at the C function-table level, so the
//! code under test runs exactly as it would against SteamVR:
//!
//! ```
//! use rsvr_openvr::{AppType, Context, mock::{MockDevice, MockRuntime}, sys};
//!
//! let mock = MockRuntime::new();
//! mock.with(|s| s.devices.push(MockDevice::hmd("Index")));
//!
//! let vr = Context::init_with(mock.runtime(), AppType::Overlay)?;
//! let ov = vr.overlay()?;
//! let h = ov.create_overlay("com.example.panel", "Panel")?;
//! ov.show_overlay(h)?;
//!
//! mock.with(|s| assert!(s.overlay_by_key("com.example.panel").unwrap().visible));
//! # Ok::<(), rsvr_openvr::Error>(())
//! ```
//!
//! - One `MockRuntime` at a time per process; `new()` waits for the previous
//!   one to drop, so tests using it run one after another.
//! - Inspect and change the fake world with [`MockRuntime::with`]. Don't call
//!   OpenVR from inside `with` (it holds the state lock).
//! - Methods the mock doesn't implement return
//!   [`Error::Unsupported`](crate::Error::Unsupported), naming the method.
//!   Add them in `src/mock.rs`.

use crate::math;
use crate::sys::{self, legacy::v1_14_15 as old};
use core::ffi::{CStr, c_char, c_void};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{LazyLock, Mutex, MutexGuard};

// ------------------------------------------------------------------ state

/// A tracked-device property value.
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    String(String),
    Bool(bool),
    Float(f32),
    Int32(i32),
    Uint64(u64),
    Matrix34([[f32; 4]; 3]),
}

#[derive(Clone, Debug)]
pub struct MockDevice {
    pub class: sys::ETrackedDeviceClass,
    pub connected: bool,
    pub role: sys::ETrackedControllerRole,
    pub activity: sys::EDeviceActivityLevel,
    /// Pose in standing space.
    pub pose: sys::HmdMatrix34_t,
    pub props: HashMap<i32, Prop>,
}

impl MockDevice {
    pub fn new(class: sys::ETrackedDeviceClass, model: &str) -> Self {
        let mut props = HashMap::new();
        props.insert(sys::ETrackedDeviceProperty::Prop_ModelNumber_String.0, Prop::String(model.into()));
        props.insert(sys::ETrackedDeviceProperty::Prop_SerialNumber_String.0, Prop::String(format!("MOCK-{model}")));
        Self {
            class,
            connected: true,
            role: sys::ETrackedControllerRole::TrackedControllerRole_Invalid,
            activity: sys::EDeviceActivityLevel::k_EDeviceActivityLevel_UserInteraction,
            pose: math::identity(),
            props,
        }
    }

    /// A headset at standing height.
    pub fn hmd(model: &str) -> Self {
        let mut d = Self::new(sys::ETrackedDeviceClass::TrackedDeviceClass_HMD, model);
        d.pose = math::translation(0.0, 1.7, 0.0);
        d
    }

    pub fn controller(model: &str, role: sys::ETrackedControllerRole) -> Self {
        let mut d = Self::new(sys::ETrackedDeviceClass::TrackedDeviceClass_Controller, model);
        d.role = role;
        d.pose = math::translation(if role == sys::ETrackedControllerRole::TrackedControllerRole_LeftHand { -0.25 } else { 0.25 }, 1.1, -0.3);
        d
    }

    pub fn tracker(model: &str) -> Self {
        Self::new(sys::ETrackedDeviceClass::TrackedDeviceClass_GenericTracker, model)
    }

    pub fn with_prop(mut self, p: sys::ETrackedDeviceProperty, v: Prop) -> Self {
        self.props.insert(p.0, v);
        self
    }
}

/// Where an overlay was placed, as last set.
#[derive(Clone, Debug, PartialEq)]
pub enum MockPlacement {
    None,
    Absolute(sys::ETrackingUniverseOrigin, [[f32; 4]; 3]),
    Device(sys::TrackedDeviceIndex_t, [[f32; 4]; 3]),
    Overlay(sys::VROverlayHandle_t, [[f32; 4]; 3]),
}

#[derive(Clone, Debug)]
pub struct MockOverlay {
    pub key: String,
    pub name: String,
    pub dashboard: bool,
    pub visible: bool,
    pub width: f32,
    pub alpha: f32,
    pub color: [f32; 3],
    pub curvature: f32,
    pub sort_order: u32,
    pub texel_aspect: f32,
    pub flags: u32,
    pub input_method: sys::VROverlayInputMethod,
    pub mouse_scale: [f32; 2],
    pub placement: MockPlacement,
    /// `Some(type)` once a texture was set; `None` after clear.
    pub texture: Option<sys::ETextureType>,
    pub image_file: Option<String>,
    pub events: VecDeque<crate::Event>,
}

/// Play area and boundary, live or working copy.
#[derive(Clone, Debug)]
pub struct MockChaperoneData {
    pub standing_zero_to_raw: [[f32; 4]; 3],
    pub seated_zero_to_raw: [[f32; 4]; 3],
    pub play_area: (f32, f32),
    pub bounds: Vec<[[f32; 3]; 4]>,
}

impl Default for MockChaperoneData {
    fn default() -> Self {
        let (x, z) = (2.0, 1.5);
        let corners = [[-x / 2.0, 0.0, -z / 2.0], [x / 2.0, 0.0, -z / 2.0], [x / 2.0, 0.0, z / 2.0], [-x / 2.0, 0.0, z / 2.0]];
        let bounds = (0..4)
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                [[a[0], 0.0, a[2]], [b[0], 0.0, b[2]], [b[0], 2.43, b[2]], [a[0], 2.43, a[2]]]
            })
            .collect();
        Self { standing_zero_to_raw: math::identity().m, seated_zero_to_raw: math::translation(0.0, 1.2, 0.0).m, play_area: (x, z), bounds }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Setting {
    Bool(bool),
    Int32(i32),
    Float(f32),
    String(String),
}

/// The fake world. Public fields: read and change them in tests.
pub struct MockState {
    /// Device slots, index = position (0 is the headset by convention).
    pub devices: Vec<MockDevice>,
    pub overlays: BTreeMap<sys::VROverlayHandle_t, MockOverlay>,
    pub settings: BTreeMap<(String, String), Setting>,
    pub live: MockChaperoneData,
    pub working: MockChaperoneData,
    pub calibration: sys::ChaperoneCalibrationState,
    pub bounds_forced: bool,
    pub preview_shown: bool,
    /// How many times the working copy was committed.
    pub commits: u32,
    pub dashboard_visible: bool,
    /// Key of the overlay `ShowDashboard` last opened.
    pub active_dashboard: Option<String>,
    /// System event queue (`PollNextEvent`).
    pub events: VecDeque<crate::Event>,
    /// Registered `.vrmanifest` paths with their `temporary` flag.
    pub manifests: Vec<(String, bool)>,
    pub installed_apps: Vec<String>,
    pub auto_launch: HashMap<String, bool>,
    pub process_keys: HashMap<u32, String>,
    pub tracking_space: sys::ETrackingUniverseOrigin,
    /// Make the next `VR_Init` fail with this error.
    pub init_error: Option<sys::EVRInitError>,
    pub app_type: Option<sys::EVRApplicationType>,
    /// Every OpenVR method called, in order (`"IVROverlay::CreateOverlay"`).
    pub calls: Vec<&'static str>,
    next_handle: u64,
}

impl Default for MockState {
    fn default() -> Self {
        let live = MockChaperoneData::default();
        Self {
            devices: Vec::new(),
            overlays: BTreeMap::new(),
            settings: BTreeMap::new(),
            working: live.clone(),
            live,
            calibration: sys::ChaperoneCalibrationState::ChaperoneCalibrationState_OK,
            bounds_forced: false,
            preview_shown: false,
            commits: 0,
            dashboard_visible: false,
            active_dashboard: None,
            events: VecDeque::new(),
            manifests: Vec::new(),
            installed_apps: Vec::new(),
            auto_launch: HashMap::new(),
            process_keys: HashMap::new(),
            tracking_space: sys::ETrackingUniverseOrigin::TrackingUniverseStanding,
            init_error: None,
            app_type: None,
            calls: Vec::new(),
            next_handle: 0x1000,
        }
    }
}

impl MockState {
    pub fn overlay_by_key(&self, key: &str) -> Option<&MockOverlay> {
        self.overlays.values().find(|o| o.key == key)
    }

    pub fn handle_of(&self, key: &str) -> Option<sys::VROverlayHandle_t> {
        self.overlays.iter().find(|(_, o)| o.key == key).map(|(h, _)| *h)
    }

    /// Queue a system event.
    pub fn push_event(&mut self, kind: sys::EVREventType, device: sys::TrackedDeviceIndex_t) {
        self.events.push_back(event(kind, device, sys::VREvent_Data_t::default()));
    }

    /// Queue a laser-mouse event on an overlay: `x`, `y` in mouse-scale
    /// units (y up from the bottom, as SteamVR sends them).
    pub fn push_mouse(&mut self, overlay: sys::VROverlayHandle_t, kind: sys::EVREventType, x: f32, y: f32, button: u32) {
        let mut d = sys::VREvent_Data_t::default();
        d.mouse = sys::VREvent_Mouse_t { x, y, button, cursorIndex: 0 };
        if let Some(o) = self.overlays.get_mut(&overlay) {
            o.events.push_back(event(kind, 1, d));
        }
    }

    /// Queue a scroll event on an overlay.
    pub fn push_scroll(&mut self, overlay: sys::VROverlayHandle_t, x_delta: f32, y_delta: f32) {
        let mut d = sys::VREvent_Data_t::default();
        d.scroll = sys::VREvent_Scroll_t { xdelta: x_delta, ydelta: y_delta, unused: 0, viewportscale: 1.0, cursorIndex: 0 };
        if let Some(o) = self.overlays.get_mut(&overlay) {
            o.events.push_back(event(sys::EVREventType::VREvent_ScrollSmooth, 1, d));
        }
    }

    /// Queue SteamVR-keyboard text for an overlay (up to 7 bytes per event).
    pub fn push_keyboard_text(&mut self, overlay: sys::VROverlayHandle_t, text: &str) {
        let mut d = sys::VREvent_Data_t::default();
        let mut k = sys::VREvent_Keyboard_t::default();
        for (i, b) in text.bytes().take(7).enumerate() {
            k.cNewInput[i] = b as c_char;
        }
        d.keyboard = k;
        if let Some(o) = self.overlays.get_mut(&overlay) {
            o.events.push_back(event(sys::EVREventType::VREvent_KeyboardCharInput, 0, d));
        }
    }
}

fn event(kind: sys::EVREventType, device: u32, data: sys::VREvent_Data_t) -> crate::Event {
    crate::Event { raw: sys::VREvent_t { eventType: kind.0 as u32, trackedDeviceIndex: device, eventAgeSeconds: 0.0, data } }
}

static STATE: Mutex<Option<MockState>> = Mutex::new(None);
static EXCLUSIVE: Mutex<()> = Mutex::new(());

fn state() -> MutexGuard<'static, Option<MockState>> {
    STATE.lock().unwrap_or_else(|p| p.into_inner())
}

/// Run `f` on the state, logging the call. Panics if no mock is installed.
fn with<R>(call: &'static str, f: impl FnOnce(&mut MockState) -> R) -> R {
    let mut g = state();
    let s = g.as_mut().expect("rsvr-openvr mock: no MockRuntime alive");
    s.calls.push(call);
    f(s)
}

// ---------------------------------------------------------------- runtime

/// Owns the fake runtime; see the [module docs](self).
pub struct MockRuntime {
    _exclusive: MutexGuard<'static, ()>,
}

impl MockRuntime {
    /// Install a fresh fake world. Waits while another `MockRuntime` lives.
    pub fn new() -> Self {
        let g = EXCLUSIVE.lock().unwrap_or_else(|p| p.into_inner());
        *state() = Some(MockState::default());
        Self { _exclusive: g }
    }

    /// A [`sys::Runtime`] for [`Context::init_with`](crate::Context::init_with).
    pub fn runtime(&self) -> sys::Runtime {
        let entry = sys::EntryPoints {
            init_internal2: Some(init_internal2),
            init_internal: None,
            shutdown_internal,
            is_hmd_present,
            is_runtime_installed,
            get_generic_interface,
            is_interface_version_valid: Some(is_interface_version_valid),
            init_error_as_english: None,
            init_error_as_symbol: None,
        };
        // SAFETY: our tables are the generated types and are 'static.
        unsafe { sys::Runtime::from_entry_points(entry) }
    }

    /// Read or change the fake world.
    pub fn with<R>(&self, f: impl FnOnce(&mut MockState) -> R) -> R {
        f(state().as_mut().expect("mock state"))
    }
}

impl Default for MockRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MockRuntime {
    fn drop(&mut self) {
        *state() = None;
    }
}

unsafe extern "C" fn init_internal2(err: *mut sys::EVRInitError, app: sys::EVRApplicationType, _info: *const c_char) -> u32 {
    let e = with("VR_InitInternal2", |s| {
        s.app_type = Some(app);
        s.init_error.take()
    });
    // SAFETY: caller passes a valid out-pointer.
    unsafe { *err = e.unwrap_or(sys::EVRInitError::VRInitError_None) };
    1
}

unsafe extern "C" fn shutdown_internal() {
    let mut g = state();
    if let Some(s) = g.as_mut() {
        s.calls.push("VR_ShutdownInternal");
        s.app_type = None;
    }
}

unsafe extern "C" fn is_hmd_present() -> bool {
    with("VR_IsHmdPresent", |s| s.devices.iter().any(|d| d.class == sys::ETrackedDeviceClass::TrackedDeviceClass_HMD && d.connected))
}

unsafe extern "C" fn is_runtime_installed() -> bool {
    true
}

unsafe extern "C" fn is_interface_version_valid(v: *const c_char) -> bool {
    // SAFETY: caller passes a C string.
    let v = unsafe { CStr::from_ptr(v) };
    [sys::IVRSystem_Version, sys::IVROverlay_Version, sys::IVRSettings_Version, sys::IVRChaperone_Version, sys::IVRChaperoneSetup_Version, sys::IVRApplications_Version, sys::IVRCompositor_Version, old::IVROverlay_Version]
        .contains(&v)
}

struct Tables {
    system: sys::IVRSystem_FnTable,
    overlay: sys::IVROverlay_FnTable,
    overlay_024: old::IVROverlay_FnTable,
    settings: sys::IVRSettings_FnTable,
    chaperone: sys::IVRChaperone_FnTable,
    chaperone_setup: sys::IVRChaperoneSetup_FnTable,
    applications: sys::IVRApplications_FnTable,
    compositor: sys::IVRCompositor_FnTable,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| Tables {
    system: system_table(),
    overlay: overlay_table(),
    overlay_024: old::IVROverlay_FnTable { SetOverlayTransformOverlayRelative: Some(ov_set_overlay_relative), ..Default::default() },
    settings: settings_table(),
    chaperone: chaperone_table(),
    chaperone_setup: chaperone_setup_table(),
    applications: applications_table(),
    compositor: sys::IVRCompositor_FnTable { GetTrackingSpace: Some(comp_tracking_space), ..Default::default() },
});

unsafe extern "C" fn get_generic_interface(name: *const c_char, err: *mut sys::EVRInitError) -> *mut c_void {
    use sys::Interface;
    // SAFETY: caller passes a C string.
    let name = unsafe { CStr::from_ptr(name) };
    let t = &*TABLES;
    let p: *const c_void = if name == sys::IVRSystem::FN_TABLE {
        (&t.system as *const sys::IVRSystem_FnTable).cast()
    } else if name == sys::IVROverlay::FN_TABLE {
        (&t.overlay as *const sys::IVROverlay_FnTable).cast()
    } else if name == old::IVROverlay::FN_TABLE {
        (&t.overlay_024 as *const old::IVROverlay_FnTable).cast()
    } else if name == sys::IVRSettings::FN_TABLE {
        (&t.settings as *const sys::IVRSettings_FnTable).cast()
    } else if name == sys::IVRChaperone::FN_TABLE {
        (&t.chaperone as *const sys::IVRChaperone_FnTable).cast()
    } else if name == sys::IVRChaperoneSetup::FN_TABLE {
        (&t.chaperone_setup as *const sys::IVRChaperoneSetup_FnTable).cast()
    } else if name == sys::IVRApplications::FN_TABLE {
        (&t.applications as *const sys::IVRApplications_FnTable).cast()
    } else if name == sys::IVRCompositor::FN_TABLE {
        (&t.compositor as *const sys::IVRCompositor_FnTable).cast()
    } else {
        core::ptr::null()
    };
    // SAFETY: caller passes a valid out-pointer.
    unsafe {
        *err = if p.is_null() { sys::EVRInitError::VRInitError_Init_InterfaceNotFound } else { sys::EVRInitError::VRInitError_None };
    }
    p.cast_mut()
}

// ----------------------------------------------------------------- helpers

/// # Safety
/// `p` must be null or a valid C string.
unsafe fn s(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}

/// Write `v` into a caller buffer; returns the size needed incl. NUL.
///
/// # Safety
/// `buf` must be null or valid for `len` bytes.
unsafe fn write_str(v: &str, buf: *mut c_char, len: u32) -> (u32, bool) {
    let need = v.len() as u32 + 1;
    if buf.is_null() || len < need {
        return (need, false);
    }
    // SAFETY: checked length above.
    unsafe {
        core::ptr::copy_nonoverlapping(v.as_ptr(), buf.cast(), v.len());
        *buf.add(v.len()) = 0;
    }
    (need, true)
}

/// # Safety
/// `p` must be null or valid for writes.
unsafe fn out<T>(p: *mut T, v: T) {
    if !p.is_null() {
        // SAFETY: per the contract.
        unsafe { *p = v };
    }
}

// ------------------------------------------------------------------ system

use sys::ETrackedPropertyError as PE;

fn system_table() -> sys::IVRSystem_FnTable {
    sys::IVRSystem_FnTable {
        GetTrackedDeviceClass: Some(sys_class),
        IsTrackedDeviceConnected: Some(sys_connected),
        GetStringTrackedDeviceProperty: Some(sys_string_prop),
        GetBoolTrackedDeviceProperty: Some(sys_bool_prop),
        GetFloatTrackedDeviceProperty: Some(sys_float_prop),
        GetInt32TrackedDeviceProperty: Some(sys_int32_prop),
        GetUint64TrackedDeviceProperty: Some(sys_uint64_prop),
        GetMatrix34TrackedDeviceProperty: Some(sys_matrix_prop),
        GetDeviceToAbsoluteTrackingPose: Some(sys_poses),
        GetControllerRoleForTrackedDeviceIndex: Some(sys_role),
        GetTrackedDeviceIndexForControllerRole: Some(sys_index_for_role),
        GetTrackedDeviceActivityLevel: Some(sys_activity),
        PollNextEvent: Some(sys_poll_event),
        GetRawZeroPoseToStandingAbsoluteTrackingPose: Some(sys_raw_zero_to_standing),
        GetSeatedZeroPoseToStandingAbsoluteTrackingPose: Some(sys_seated_zero_to_standing),
        IsInputAvailable: Some(sys_input_available),
        ..Default::default()
    }
}

unsafe extern "system" fn sys_class(i: u32) -> sys::ETrackedDeviceClass {
    with("IVRSystem::GetTrackedDeviceClass", |s| s.devices.get(i as usize).map_or(sys::ETrackedDeviceClass::TrackedDeviceClass_Invalid, |d| d.class))
}

unsafe extern "system" fn sys_connected(i: u32) -> bool {
    with("IVRSystem::IsTrackedDeviceConnected", |s| s.devices.get(i as usize).is_some_and(|d| d.connected))
}

fn prop(s: &MockState, i: u32, p: sys::ETrackedDeviceProperty) -> Result<Prop, PE> {
    let d = s.devices.get(i as usize).ok_or(PE::TrackedProp_InvalidDevice)?;
    d.props.get(&p.0).cloned().ok_or(PE::TrackedProp_UnknownProperty)
}

unsafe extern "system" fn sys_string_prop(i: u32, p: sys::ETrackedDeviceProperty, buf: *mut c_char, len: u32, err: *mut PE) -> u32 {
    let r = with("IVRSystem::GetStringTrackedDeviceProperty", |s| prop(s, i, p));
    // SAFETY: caller's buffers.
    unsafe {
        match r {
            Ok(Prop::String(v)) => {
                let (need, ok) = write_str(&v, buf, len);
                out(err, if ok { PE::TrackedProp_Success } else { PE::TrackedProp_BufferTooSmall });
                need
            }
            Ok(_) => {
                out(err, PE::TrackedProp_WrongDataType);
                0
            }
            Err(e) => {
                out(err, e);
                0
            }
        }
    }
}

macro_rules! typed_prop {
    ($name:ident, $call:literal, $ty:ty, $variant:ident, $default:expr) => {
        unsafe extern "system" fn $name(i: u32, p: sys::ETrackedDeviceProperty, err: *mut PE) -> $ty {
            let r = with($call, |s| prop(s, i, p));
            // SAFETY: caller's out-pointer.
            unsafe {
                match r {
                    Ok(Prop::$variant(v)) => {
                        out(err, PE::TrackedProp_Success);
                        v.into()
                    }
                    Ok(_) => {
                        out(err, PE::TrackedProp_WrongDataType);
                        $default
                    }
                    Err(e) => {
                        out(err, e);
                        $default
                    }
                }
            }
        }
    };
}
typed_prop!(sys_bool_prop, "IVRSystem::GetBoolTrackedDeviceProperty", bool, Bool, false);
typed_prop!(sys_float_prop, "IVRSystem::GetFloatTrackedDeviceProperty", f32, Float, 0.0);
typed_prop!(sys_int32_prop, "IVRSystem::GetInt32TrackedDeviceProperty", i32, Int32, 0);
typed_prop!(sys_uint64_prop, "IVRSystem::GetUint64TrackedDeviceProperty", u64, Uint64, 0);

unsafe extern "system" fn sys_matrix_prop(i: u32, p: sys::ETrackedDeviceProperty, err: *mut PE) -> sys::HmdMatrix34_t {
    let r = with("IVRSystem::GetMatrix34TrackedDeviceProperty", |s| prop(s, i, p));
    // SAFETY: caller's out-pointer.
    unsafe {
        match r {
            Ok(Prop::Matrix34(m)) => {
                out(err, PE::TrackedProp_Success);
                sys::HmdMatrix34_t { m }
            }
            Ok(_) => {
                out(err, PE::TrackedProp_WrongDataType);
                sys::HmdMatrix34_t::default()
            }
            Err(e) => {
                out(err, e);
                sys::HmdMatrix34_t::default()
            }
        }
    }
}

unsafe extern "system" fn sys_poses(origin: sys::ETrackingUniverseOrigin, _ahead: f32, poses: *mut sys::TrackedDevicePose_t, n: u32) {
    let devs = with("IVRSystem::GetDeviceToAbsoluteTrackingPose", |s| (s.devices.clone(), s.live.clone()));
    for i in 0..n as usize {
        let mut p = sys::TrackedDevicePose_t::default();
        if let Some(d) = devs.0.get(i) {
            let m = match origin {
                // Standing pose in raw space = standing zero (in raw) * pose.
                sys::ETrackingUniverseOrigin::TrackingUniverseRawAndUncalibrated => math::mul(&sys::HmdMatrix34_t { m: devs.1.standing_zero_to_raw }, &d.pose),
                _ => d.pose,
            };
            p.mDeviceToAbsoluteTracking = m;
            p.bPoseIsValid = d.connected;
            p.bDeviceIsConnected = d.connected;
            p.eTrackingResult = sys::ETrackingResult::TrackingResult_Running_OK;
        }
        // SAFETY: caller's array of n poses.
        unsafe { *poses.add(i) = p };
    }
}

unsafe extern "system" fn sys_role(i: u32) -> sys::ETrackedControllerRole {
    with("IVRSystem::GetControllerRoleForTrackedDeviceIndex", |s| s.devices.get(i as usize).map_or(sys::ETrackedControllerRole::TrackedControllerRole_Invalid, |d| d.role))
}

unsafe extern "system" fn sys_index_for_role(role: sys::ETrackedControllerRole) -> u32 {
    with("IVRSystem::GetTrackedDeviceIndexForControllerRole", |s| {
        s.devices.iter().position(|d| d.role == role && d.connected).map_or(sys::k_unTrackedDeviceIndexInvalid, |i| i as u32)
    })
}

unsafe extern "system" fn sys_activity(i: u32) -> sys::EDeviceActivityLevel {
    with("IVRSystem::GetTrackedDeviceActivityLevel", |s| s.devices.get(i as usize).map_or(sys::EDeviceActivityLevel::k_EDeviceActivityLevel_Unknown, |d| d.activity))
}

unsafe extern "system" fn sys_poll_event(e: *mut sys::VREvent_t, _size: u32) -> bool {
    match with("IVRSystem::PollNextEvent", |s| s.events.pop_front()) {
        Some(ev) => {
            // SAFETY: caller's out-pointer.
            unsafe { *e = ev.raw };
            true
        }
        None => false,
    }
}

unsafe extern "system" fn sys_raw_zero_to_standing() -> sys::HmdMatrix34_t {
    with("IVRSystem::GetRawZeroPoseToStandingAbsoluteTrackingPose", |s| math::inverse_rigid(&sys::HmdMatrix34_t { m: s.live.standing_zero_to_raw }))
}

unsafe extern "system" fn sys_seated_zero_to_standing() -> sys::HmdMatrix34_t {
    with("IVRSystem::GetSeatedZeroPoseToStandingAbsoluteTrackingPose", |s| {
        let raw_to_standing = math::inverse_rigid(&sys::HmdMatrix34_t { m: s.live.standing_zero_to_raw });
        math::mul(&raw_to_standing, &sys::HmdMatrix34_t { m: s.live.seated_zero_to_raw })
    })
}

unsafe extern "system" fn sys_input_available() -> bool {
    with("IVRSystem::IsInputAvailable", |s| !s.dashboard_visible)
}

// ----------------------------------------------------------------- overlay

use sys::EVROverlayError as OE;

fn overlay_table() -> sys::IVROverlay_FnTable {
    sys::IVROverlay_FnTable {
        CreateOverlay: Some(ov_create),
        CreateDashboardOverlay: Some(ov_create_dashboard),
        FindOverlay: Some(ov_find),
        DestroyOverlay: Some(ov_destroy),
        GetOverlayKey: Some(ov_key),
        ShowOverlay: Some(ov_show),
        HideOverlay: Some(ov_hide),
        IsOverlayVisible: Some(ov_is_visible),
        SetOverlayFlag: Some(ov_set_flag),
        GetOverlayFlags: Some(ov_flags),
        SetOverlayWidthInMeters: Some(ov_width),
        SetOverlayAlpha: Some(ov_alpha),
        SetOverlayColor: Some(ov_color),
        SetOverlayCurvature: Some(ov_curvature),
        SetOverlaySortOrder: Some(ov_sort),
        SetOverlayTexelAspect: Some(ov_texel_aspect),
        SetOverlayInputMethod: Some(ov_input_method),
        SetOverlayMouseScale: Some(ov_mouse_scale),
        SetOverlayTransformAbsolute: Some(ov_absolute),
        SetOverlayTransformTrackedDeviceRelative: Some(ov_device_relative),
        SetOverlayTexture: Some(ov_texture),
        ClearOverlayTexture: Some(ov_clear_texture),
        SetOverlayFromFile: Some(ov_from_file),
        PollNextOverlayEvent: Some(ov_poll_event),
        IsDashboardVisible: Some(ov_dashboard_visible),
        IsActiveDashboardOverlay: Some(ov_active_dashboard),
        ShowDashboard: Some(ov_show_dashboard),
        ..Default::default()
    }
}

fn new_overlay(s: &mut MockState, key: String, name: String, dashboard: bool) -> Result<u64, OE> {
    if s.overlays.values().any(|o| o.key == key) {
        return Err(OE::VROverlayError_KeyInUse);
    }
    s.next_handle += 1;
    let h = s.next_handle;
    s.overlays.insert(
        h,
        MockOverlay {
            key,
            name,
            dashboard,
            visible: false,
            width: 1.0,
            alpha: 1.0,
            color: [1.0; 3],
            curvature: 0.0,
            sort_order: 0,
            texel_aspect: 1.0,
            flags: 0,
            input_method: sys::VROverlayInputMethod::VROverlayInputMethod_None,
            mouse_scale: [1.0, 1.0],
            placement: MockPlacement::None,
            texture: None,
            image_file: None,
            events: VecDeque::new(),
        },
    );
    Ok(h)
}

unsafe extern "system" fn ov_create(key: *const c_char, name: *const c_char, h: *mut u64) -> OE {
    // SAFETY: caller's strings and out-pointer.
    let (key, name) = unsafe { (s(key), s(name)) };
    match with("IVROverlay::CreateOverlay", |st| new_overlay(st, key, name, false)) {
        Ok(v) => {
            // SAFETY: as above.
            unsafe { out(h, v) };
            OE::VROverlayError_None
        }
        Err(e) => e,
    }
}

unsafe extern "system" fn ov_create_dashboard(key: *const c_char, name: *const c_char, main: *mut u64, thumb: *mut u64) -> OE {
    // SAFETY: caller's strings.
    let (key, name) = unsafe { (s(key), s(name)) };
    let r = with("IVROverlay::CreateDashboardOverlay", |st| {
        let m = new_overlay(st, key.clone(), name.clone(), true)?;
        let t = new_overlay(st, format!("{key}.thumbnail"), name, false)?;
        Ok::<_, OE>((m, t))
    });
    match r {
        Ok((m, t)) => {
            // SAFETY: caller's out-pointers.
            unsafe {
                out(main, m);
                out(thumb, t);
            }
            OE::VROverlayError_None
        }
        Err(e) => e,
    }
}

unsafe extern "system" fn ov_find(key: *const c_char, h: *mut u64) -> OE {
    // SAFETY: caller's string.
    let key = unsafe { s(key) };
    match with("IVROverlay::FindOverlay", |st| st.handle_of(&key)) {
        Some(v) => {
            // SAFETY: caller's out-pointer.
            unsafe { out(h, v) };
            OE::VROverlayError_None
        }
        None => OE::VROverlayError_UnknownOverlay,
    }
}

/// Apply `f` to an overlay, or report it unknown.
fn on_overlay(call: &'static str, h: u64, f: impl FnOnce(&mut MockOverlay)) -> OE {
    with(call, |s| match s.overlays.get_mut(&h) {
        Some(o) => {
            f(o);
            OE::VROverlayError_None
        }
        None => OE::VROverlayError_InvalidHandle,
    })
}

unsafe extern "system" fn ov_destroy(h: u64) -> OE {
    with("IVROverlay::DestroyOverlay", |s| if s.overlays.remove(&h).is_some() { OE::VROverlayError_None } else { OE::VROverlayError_InvalidHandle })
}

unsafe extern "system" fn ov_key(h: u64, buf: *mut c_char, len: u32, err: *mut OE) -> u32 {
    let key = with("IVROverlay::GetOverlayKey", |s| s.overlays.get(&h).map(|o| o.key.clone()));
    // SAFETY: caller's buffers.
    unsafe {
        match key {
            Some(k) => {
                let (need, ok) = write_str(&k, buf, len);
                out(err, if ok { OE::VROverlayError_None } else { OE::VROverlayError_ArrayTooSmall });
                need
            }
            None => {
                out(err, OE::VROverlayError_InvalidHandle);
                0
            }
        }
    }
}

unsafe extern "system" fn ov_show(h: u64) -> OE {
    on_overlay("IVROverlay::ShowOverlay", h, |o| o.visible = true)
}

unsafe extern "system" fn ov_hide(h: u64) -> OE {
    on_overlay("IVROverlay::HideOverlay", h, |o| o.visible = false)
}

unsafe extern "system" fn ov_is_visible(h: u64) -> bool {
    with("IVROverlay::IsOverlayVisible", |s| s.overlays.get(&h).is_some_and(|o| o.visible))
}

unsafe extern "system" fn ov_set_flag(h: u64, flag: sys::VROverlayFlags, on: bool) -> OE {
    on_overlay("IVROverlay::SetOverlayFlag", h, |o| if on { o.flags |= flag.0 as u32 } else { o.flags &= !(flag.0 as u32) })
}

unsafe extern "system" fn ov_flags(h: u64, f: *mut u32) -> OE {
    let v = with("IVROverlay::GetOverlayFlags", |s| s.overlays.get(&h).map(|o| o.flags));
    match v {
        Some(v) => {
            // SAFETY: caller's out-pointer.
            unsafe { out(f, v) };
            OE::VROverlayError_None
        }
        None => OE::VROverlayError_InvalidHandle,
    }
}

unsafe extern "system" fn ov_width(h: u64, w: f32) -> OE {
    if w <= 0.0 {
        return OE::VROverlayError_InvalidParameter;
    }
    on_overlay("IVROverlay::SetOverlayWidthInMeters", h, |o| o.width = w)
}

unsafe extern "system" fn ov_alpha(h: u64, a: f32) -> OE {
    on_overlay("IVROverlay::SetOverlayAlpha", h, |o| o.alpha = a)
}

unsafe extern "system" fn ov_color(h: u64, r: f32, g: f32, b: f32) -> OE {
    on_overlay("IVROverlay::SetOverlayColor", h, |o| o.color = [r, g, b])
}

unsafe extern "system" fn ov_curvature(h: u64, c: f32) -> OE {
    on_overlay("IVROverlay::SetOverlayCurvature", h, |o| o.curvature = c)
}

unsafe extern "system" fn ov_sort(h: u64, v: u32) -> OE {
    on_overlay("IVROverlay::SetOverlaySortOrder", h, |o| o.sort_order = v)
}

unsafe extern "system" fn ov_texel_aspect(h: u64, v: f32) -> OE {
    on_overlay("IVROverlay::SetOverlayTexelAspect", h, |o| o.texel_aspect = v)
}

unsafe extern "system" fn ov_input_method(h: u64, m: sys::VROverlayInputMethod) -> OE {
    on_overlay("IVROverlay::SetOverlayInputMethod", h, |o| o.input_method = m)
}

unsafe extern "system" fn ov_mouse_scale(h: u64, v: *const sys::HmdVector2_t) -> OE {
    // SAFETY: caller's pointer.
    let v = unsafe { *v };
    on_overlay("IVROverlay::SetOverlayMouseScale", h, |o| o.mouse_scale = v.v)
}

unsafe extern "system" fn ov_absolute(h: u64, origin: sys::ETrackingUniverseOrigin, m: *const sys::HmdMatrix34_t) -> OE {
    // SAFETY: caller's pointer.
    let m = unsafe { *m };
    on_overlay("IVROverlay::SetOverlayTransformAbsolute", h, |o| o.placement = MockPlacement::Absolute(origin, m.m))
}

unsafe extern "system" fn ov_device_relative(h: u64, dev: u32, m: *const sys::HmdMatrix34_t) -> OE {
    // SAFETY: caller's pointer.
    let m = unsafe { *m };
    on_overlay("IVROverlay::SetOverlayTransformTrackedDeviceRelative", h, |o| o.placement = MockPlacement::Device(dev, m.m))
}

unsafe extern "system" fn ov_set_overlay_relative(h: u64, parent: u64, m: *const old::HmdMatrix34_t) -> old::EVROverlayError {
    // SAFETY: caller's pointer.
    let m = unsafe { *m };
    let known = with("IVROverlay_024::SetOverlayTransformOverlayRelative", |s| s.overlays.contains_key(&parent));
    if !known {
        return old::EVROverlayError::VROverlayError_InvalidHandle;
    }
    old::EVROverlayError(on_overlay("IVROverlay_024::SetOverlayTransformOverlayRelative", h, |o| o.placement = MockPlacement::Overlay(parent, m.m)).0)
}

unsafe extern "system" fn ov_texture(h: u64, t: *const sys::Texture_t) -> OE {
    // SAFETY: caller's pointer.
    let t = unsafe { *t };
    on_overlay("IVROverlay::SetOverlayTexture", h, |o| o.texture = Some(t.eType))
}

unsafe extern "system" fn ov_clear_texture(h: u64) -> OE {
    on_overlay("IVROverlay::ClearOverlayTexture", h, |o| {
        o.texture = None;
        o.image_file = None;
    })
}

unsafe extern "system" fn ov_from_file(h: u64, p: *const c_char) -> OE {
    // SAFETY: caller's string.
    let p = unsafe { s(p) };
    on_overlay("IVROverlay::SetOverlayFromFile", h, |o| o.image_file = Some(p))
}

unsafe extern "system" fn ov_poll_event(h: u64, e: *mut sys::VREvent_t, _size: u32) -> bool {
    match with("IVROverlay::PollNextOverlayEvent", |s| s.overlays.get_mut(&h).and_then(|o| o.events.pop_front())) {
        Some(ev) => {
            // SAFETY: caller's out-pointer.
            unsafe { *e = ev.raw };
            true
        }
        None => false,
    }
}

unsafe extern "system" fn ov_dashboard_visible() -> bool {
    with("IVROverlay::IsDashboardVisible", |s| s.dashboard_visible)
}

unsafe extern "system" fn ov_active_dashboard(h: u64) -> bool {
    with("IVROverlay::IsActiveDashboardOverlay", |s| {
        s.dashboard_visible && s.overlays.get(&h).is_some_and(|o| Some(&o.key) == s.active_dashboard.as_ref())
    })
}

unsafe extern "system" fn ov_show_dashboard(key: *const c_char) {
    // SAFETY: caller's string.
    let key = unsafe { s(key) };
    with("IVROverlay::ShowDashboard", |s| {
        s.dashboard_visible = true;
        s.active_dashboard = Some(key);
    })
}

// ---------------------------------------------------------------- settings

use sys::EVRSettingsError as SE;

fn settings_table() -> sys::IVRSettings_FnTable {
    sys::IVRSettings_FnTable {
        GetBool: Some(set_get_bool),
        GetInt32: Some(set_get_int32),
        GetFloat: Some(set_get_float),
        GetString: Some(set_get_string),
        SetBool: Some(set_set_bool),
        SetInt32: Some(set_set_int32),
        SetFloat: Some(set_set_float),
        SetString: Some(set_set_string),
        RemoveKeyInSection: Some(set_remove_key),
        RemoveSection: Some(set_remove_section),
        ..Default::default()
    }
}

/// # Safety
/// C strings from the caller.
unsafe fn sk(sec: *const c_char, key: *const c_char) -> (String, String) {
    unsafe { (s(sec), s(key)) }
}

fn get_setting(call: &'static str, k: (String, String)) -> Result<Setting, SE> {
    with(call, |s| s.settings.get(&k).cloned()).ok_or(SE::VRSettingsError_UnsetSettingHasNoDefault)
}

macro_rules! typed_setting {
    ($get:ident, $set:ident, $gcall:literal, $scall:literal, $ty:ty, $variant:ident, $default:expr) => {
        unsafe extern "system" fn $get(sec: *const c_char, key: *const c_char, err: *mut SE) -> $ty {
            // SAFETY: caller's strings and out-pointer.
            unsafe {
                match get_setting($gcall, sk(sec, key)) {
                    Ok(Setting::$variant(v)) => {
                        out(err, SE::VRSettingsError_None);
                        v
                    }
                    Ok(_) => {
                        out(err, SE::VRSettingsError_ReadFailed);
                        $default
                    }
                    Err(e) => {
                        out(err, e);
                        $default
                    }
                }
            }
        }

        unsafe extern "system" fn $set(sec: *const c_char, key: *const c_char, v: $ty, err: *mut SE) {
            // SAFETY: caller's strings and out-pointer.
            let k = unsafe { sk(sec, key) };
            with($scall, |s| s.settings.insert(k, Setting::$variant(v)));
            // SAFETY: as above.
            unsafe { out(err, SE::VRSettingsError_None) };
        }
    };
}
typed_setting!(set_get_bool, set_set_bool, "IVRSettings::GetBool", "IVRSettings::SetBool", bool, Bool, false);
typed_setting!(set_get_int32, set_set_int32, "IVRSettings::GetInt32", "IVRSettings::SetInt32", i32, Int32, 0);
typed_setting!(set_get_float, set_set_float, "IVRSettings::GetFloat", "IVRSettings::SetFloat", f32, Float, 0.0);

unsafe extern "system" fn set_get_string(sec: *const c_char, key: *const c_char, buf: *mut c_char, len: u32, err: *mut SE) {
    // SAFETY: caller's strings, buffer and out-pointer.
    unsafe {
        match get_setting("IVRSettings::GetString", sk(sec, key)) {
            Ok(Setting::String(v)) => {
                let (_, ok) = write_str(&v, buf, len);
                out(err, if ok { SE::VRSettingsError_None } else { SE::VRSettingsError_ReadFailed });
            }
            Ok(_) => out(err, SE::VRSettingsError_ReadFailed),
            Err(e) => out(err, e),
        }
    }
}

unsafe extern "system" fn set_set_string(sec: *const c_char, key: *const c_char, v: *const c_char, err: *mut SE) {
    // SAFETY: caller's strings and out-pointer.
    let (k, v) = unsafe { (sk(sec, key), s(v)) };
    with("IVRSettings::SetString", |s| s.settings.insert(k, Setting::String(v)));
    // SAFETY: as above.
    unsafe { out(err, SE::VRSettingsError_None) };
}

unsafe extern "system" fn set_remove_key(sec: *const c_char, key: *const c_char, err: *mut SE) {
    // SAFETY: caller's strings and out-pointer.
    let k = unsafe { sk(sec, key) };
    with("IVRSettings::RemoveKeyInSection", |s| s.settings.remove(&k));
    // SAFETY: as above.
    unsafe { out(err, SE::VRSettingsError_None) };
}

unsafe extern "system" fn set_remove_section(sec: *const c_char, err: *mut SE) {
    // SAFETY: caller's string and out-pointer.
    let sec = unsafe { s(sec) };
    with("IVRSettings::RemoveSection", |s| s.settings.retain(|(sct, _), _| *sct != sec));
    // SAFETY: as above.
    unsafe { out(err, SE::VRSettingsError_None) };
}

// --------------------------------------------------------------- chaperone

fn quad(c: [[f32; 3]; 4]) -> sys::HmdQuad_t {
    sys::HmdQuad_t { vCorners: c.map(|v| sys::HmdVector3_t { v }) }
}

fn play_rect(d: &MockChaperoneData) -> sys::HmdQuad_t {
    let (x, z) = (d.play_area.0 / 2.0, d.play_area.1 / 2.0);
    quad([[-x, 0.0, -z], [x, 0.0, -z], [x, 0.0, z], [-x, 0.0, z]])
}

fn chaperone_table() -> sys::IVRChaperone_FnTable {
    sys::IVRChaperone_FnTable {
        GetCalibrationState: Some(ch_state),
        GetPlayAreaSize: Some(ch_size),
        GetPlayAreaRect: Some(ch_rect),
        ReloadInfo: Some(ch_reload),
        AreBoundsVisible: Some(ch_bounds_visible),
        ForceBoundsVisible: Some(ch_force_bounds),
        ResetZeroPose: Some(ch_reset_zero),
        ..Default::default()
    }
}

unsafe extern "system" fn ch_state() -> sys::ChaperoneCalibrationState {
    with("IVRChaperone::GetCalibrationState", |s| s.calibration)
}

unsafe extern "system" fn ch_size(x: *mut f32, z: *mut f32) -> bool {
    let (a, b) = with("IVRChaperone::GetPlayAreaSize", |s| s.live.play_area);
    // SAFETY: caller's out-pointers.
    unsafe {
        out(x, a);
        out(z, b);
    }
    true
}

unsafe extern "system" fn ch_rect(r: *mut sys::HmdQuad_t) -> bool {
    let q = with("IVRChaperone::GetPlayAreaRect", |s| play_rect(&s.live));
    // SAFETY: caller's out-pointer.
    unsafe { out(r, q) };
    true
}

unsafe extern "system" fn ch_reload() {
    with("IVRChaperone::ReloadInfo", |_| ());
}

unsafe extern "system" fn ch_bounds_visible() -> bool {
    with("IVRChaperone::AreBoundsVisible", |s| s.bounds_forced)
}

unsafe extern "system" fn ch_force_bounds(on: bool) {
    with("IVRChaperone::ForceBoundsVisible", |s| s.bounds_forced = on);
}

unsafe extern "system" fn ch_reset_zero(origin: sys::ETrackingUniverseOrigin) {
    with("IVRChaperone::ResetZeroPose", |s| {
        // Recenter: the headset's current pose (yaw + floor position) becomes the origin.
        let Some(hmd) = s.devices.iter().find(|d| d.class == sys::ETrackedDeviceClass::TrackedDeviceClass_HMD) else { return };
        let raw = math::mul(&sys::HmdMatrix34_t { m: s.live.standing_zero_to_raw }, &hmd.pose);
        let [x, y, z] = math::position(&raw);
        let yaw = (-raw.m[0][2]).atan2(raw.m[2][2]);
        let at = math::mul(&math::translation(x, 0.0, z), &math::yaw(yaw));
        match origin {
            sys::ETrackingUniverseOrigin::TrackingUniverseSeated => s.live.seated_zero_to_raw = math::mul(&at, &math::translation(0.0, y, 0.0)).m,
            _ => s.live.standing_zero_to_raw = at.m,
        }
        s.working = s.live.clone();
    });
}

fn chaperone_setup_table() -> sys::IVRChaperoneSetup_FnTable {
    sys::IVRChaperoneSetup_FnTable {
        CommitWorkingCopy: Some(cs_commit),
        RevertWorkingCopy: Some(cs_revert),
        ReloadFromDisk: Some(cs_reload),
        GetWorkingPlayAreaSize: Some(cs_size),
        SetWorkingPlayAreaSize: Some(cs_set_size),
        GetWorkingPlayAreaRect: Some(cs_rect),
        GetWorkingStandingZeroPoseToRawTrackingPose: Some(cs_standing),
        SetWorkingStandingZeroPoseToRawTrackingPose: Some(cs_set_standing),
        GetWorkingSeatedZeroPoseToRawTrackingPose: Some(cs_seated),
        SetWorkingSeatedZeroPoseToRawTrackingPose: Some(cs_set_seated),
        GetWorkingCollisionBoundsInfo: Some(cs_bounds),
        SetWorkingCollisionBoundsInfo: Some(cs_set_bounds),
        ShowWorkingSetPreview: Some(cs_show_preview),
        HideWorkingSetPreview: Some(cs_hide_preview),
        ..Default::default()
    }
}

unsafe extern "system" fn cs_commit(_f: sys::EChaperoneConfigFile) -> bool {
    with("IVRChaperoneSetup::CommitWorkingCopy", |s| {
        s.live = s.working.clone();
        s.commits += 1;
        s.events.push_back(event(sys::EVREventType::VREvent_ChaperoneUniverseHasChanged, 0, sys::VREvent_Data_t::default()));
    });
    true
}

unsafe extern "system" fn cs_revert() {
    with("IVRChaperoneSetup::RevertWorkingCopy", |s| s.working = s.live.clone());
}

unsafe extern "system" fn cs_reload(_f: sys::EChaperoneConfigFile) {
    with("IVRChaperoneSetup::ReloadFromDisk", |_| ());
}

unsafe extern "system" fn cs_size(x: *mut f32, z: *mut f32) -> bool {
    let (a, b) = with("IVRChaperoneSetup::GetWorkingPlayAreaSize", |s| s.working.play_area);
    // SAFETY: caller's out-pointers.
    unsafe {
        out(x, a);
        out(z, b);
    }
    true
}

unsafe extern "system" fn cs_set_size(x: f32, z: f32) {
    with("IVRChaperoneSetup::SetWorkingPlayAreaSize", |s| s.working.play_area = (x, z));
}

unsafe extern "system" fn cs_rect(r: *mut sys::HmdQuad_t) -> bool {
    let q = with("IVRChaperoneSetup::GetWorkingPlayAreaRect", |s| play_rect(&s.working));
    // SAFETY: caller's out-pointer.
    unsafe { out(r, q) };
    true
}

unsafe extern "system" fn cs_standing(m: *mut sys::HmdMatrix34_t) -> bool {
    let v = with("IVRChaperoneSetup::GetWorkingStandingZeroPoseToRawTrackingPose", |s| s.working.standing_zero_to_raw);
    // SAFETY: caller's out-pointer.
    unsafe { out(m, sys::HmdMatrix34_t { m: v }) };
    true
}

unsafe extern "system" fn cs_set_standing(m: *const sys::HmdMatrix34_t) {
    // SAFETY: caller's pointer.
    let m = unsafe { *m };
    with("IVRChaperoneSetup::SetWorkingStandingZeroPoseToRawTrackingPose", |s| s.working.standing_zero_to_raw = m.m);
}

unsafe extern "system" fn cs_seated(m: *mut sys::HmdMatrix34_t) -> bool {
    let v = with("IVRChaperoneSetup::GetWorkingSeatedZeroPoseToRawTrackingPose", |s| s.working.seated_zero_to_raw);
    // SAFETY: caller's out-pointer.
    unsafe { out(m, sys::HmdMatrix34_t { m: v }) };
    true
}

unsafe extern "system" fn cs_set_seated(m: *const sys::HmdMatrix34_t) {
    // SAFETY: caller's pointer.
    let m = unsafe { *m };
    with("IVRChaperoneSetup::SetWorkingSeatedZeroPoseToRawTrackingPose", |s| s.working.seated_zero_to_raw = m.m);
}

unsafe extern "system" fn cs_bounds(buf: *mut sys::HmdQuad_t, n: *mut u32) -> bool {
    let b = with("IVRChaperoneSetup::GetWorkingCollisionBoundsInfo", |s| s.working.bounds.clone());
    // SAFETY: caller's buffer of *n quads (or null to ask the count).
    unsafe {
        if buf.is_null() || (*n as usize) < b.len() {
            *n = b.len() as u32;
            return buf.is_null();
        }
        for (i, q) in b.iter().enumerate() {
            *buf.add(i) = quad(*q);
        }
        *n = b.len() as u32;
    }
    true
}

unsafe extern "system" fn cs_set_bounds(buf: *mut sys::HmdQuad_t, n: u32) {
    let quads: Vec<[[f32; 3]; 4]> = (0..n as usize)
        // SAFETY: caller's array of n quads.
        .map(|i| unsafe { *buf.add(i) }.vCorners.map(|c| c.v))
        .collect();
    with("IVRChaperoneSetup::SetWorkingCollisionBoundsInfo", |s| s.working.bounds = quads);
}

unsafe extern "system" fn cs_show_preview() {
    with("IVRChaperoneSetup::ShowWorkingSetPreview", |s| s.preview_shown = true);
}

unsafe extern "system" fn cs_hide_preview() {
    with("IVRChaperoneSetup::HideWorkingSetPreview", |s| s.preview_shown = false);
}

// ------------------------------------------------- applications, compositor

use sys::EVRApplicationError as AE;

fn applications_table() -> sys::IVRApplications_FnTable {
    sys::IVRApplications_FnTable {
        AddApplicationManifest: Some(app_add_manifest),
        IsApplicationInstalled: Some(app_installed),
        GetApplicationAutoLaunch: Some(app_auto_launch),
        SetApplicationAutoLaunch: Some(app_set_auto_launch),
        IdentifyApplication: Some(app_identify),
        GetApplicationKeyByProcessId: Some(app_key_for_pid),
        ..Default::default()
    }
}

unsafe extern "system" fn app_add_manifest(p: *const c_char, temporary: bool) -> AE {
    // SAFETY: caller's string.
    let p = unsafe { s(p) };
    with("IVRApplications::AddApplicationManifest", |s| s.manifests.push((p, temporary)));
    AE::VRApplicationError_None
}

unsafe extern "system" fn app_installed(k: *const c_char) -> bool {
    // SAFETY: caller's string.
    let k = unsafe { s(k) };
    with("IVRApplications::IsApplicationInstalled", |s| s.installed_apps.contains(&k))
}

unsafe extern "system" fn app_auto_launch(k: *const c_char) -> bool {
    // SAFETY: caller's string.
    let k = unsafe { s(k) };
    with("IVRApplications::GetApplicationAutoLaunch", |s| s.auto_launch.get(&k).copied().unwrap_or(false))
}

unsafe extern "system" fn app_set_auto_launch(k: *const c_char, on: bool) -> AE {
    // SAFETY: caller's string.
    let k = unsafe { s(k) };
    with("IVRApplications::SetApplicationAutoLaunch", |s| {
        if s.installed_apps.contains(&k) {
            s.auto_launch.insert(k, on);
            AE::VRApplicationError_None
        } else {
            AE::VRApplicationError_UnknownApplication
        }
    })
}

unsafe extern "system" fn app_identify(pid: u32, k: *const c_char) -> AE {
    // SAFETY: caller's string.
    let k = unsafe { s(k) };
    with("IVRApplications::IdentifyApplication", |s| s.process_keys.insert(pid, k));
    AE::VRApplicationError_None
}

unsafe extern "system" fn app_key_for_pid(pid: u32, buf: *mut c_char, len: u32) -> AE {
    match with("IVRApplications::GetApplicationKeyByProcessId", |s| s.process_keys.get(&pid).cloned()) {
        // SAFETY: caller's buffer.
        Some(k) => match unsafe { write_str(&k, buf, len) } {
            (_, true) => AE::VRApplicationError_None,
            _ => AE::VRApplicationError_BufferTooSmall,
        },
        None => AE::VRApplicationError_NoApplication,
    }
}

unsafe extern "system" fn comp_tracking_space() -> sys::ETrackingUniverseOrigin {
    with("IVRCompositor::GetTrackingSpace", |s| s.tracking_space)
}
