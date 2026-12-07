//! Compositor, Input, Settings, Chaperone, ChaperoneSetup, Applications.

use crate::context::{call, cstring, read_string};
use crate::error::{Error, Result, check};
use crate::sys;

// ------------------------------------------------------------- compositor

/// `IVRCompositor`: frame timing and the poses the compositor used.
/// (Scene apps also submit frames here; use [`Compositor::raw`] for that.)
pub struct Compositor<'c> {
    pub(crate) t: &'c sys::IVRCompositor_FnTable,
}

macro_rules! comp { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRCompositor", $($t)*) } }

impl<'c> Compositor<'c> {
    pub fn raw(&self) -> &'c sys::IVRCompositor_FnTable {
        self.t
    }

    /// Timing of the last `n` frames, newest first.
    pub fn frame_timings(&self, n: usize) -> Result<Vec<sys::Compositor_FrameTiming>> {
        let blank = sys::Compositor_FrameTiming { m_nSize: size_of::<sys::Compositor_FrameTiming>() as u32, ..Default::default() };
        let mut v = vec![blank; n];
        let got = comp!(self.GetFrameTimings(v.as_mut_ptr(), n as u32)) as usize;
        v.truncate(got);
        Ok(v)
    }

    pub fn cumulative_stats(&self) -> Result<sys::Compositor_CumulativeStats> {
        let mut s = sys::Compositor_CumulativeStats::default();
        comp!(self.GetCumulativeStats(&mut s, size_of::<sys::Compositor_CumulativeStats>() as u32));
        Ok(s)
    }

    /// The tracking space the scene app renders in.
    pub fn tracking_space(&self) -> Result<sys::ETrackingUniverseOrigin> {
        Ok(comp!(self.GetTrackingSpace()))
    }

    /// The pose the compositor last used for a device: `(render, game)`.
    pub fn last_pose(&self, i: sys::TrackedDeviceIndex_t) -> Result<(sys::TrackedDevicePose_t, sys::TrackedDevicePose_t)> {
        let (mut a, mut b) = (sys::TrackedDevicePose_t::default(), sys::TrackedDevicePose_t::default());
        check!(comp!(self.GetLastPoseForTrackedDeviceIndex(i, &mut a, &mut b)), Compositor, sys::EVRCompositorError::VRCompositorError_None)?;
        Ok((a, b))
    }
}

// ------------------------------------------------------------------ input

/// `IVRInput`: SteamVR Input actions (bindable by the user).
pub struct Input<'c> {
    pub(crate) t: &'c sys::IVRInput_FnTable,
}

macro_rules! inp { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRInput", $($t)*) } }
macro_rules! inpr { ($($t:tt)*) => { check!(inp!($($t)*), Input, sys::EVRInputError::VRInputError_None) } }

/// Restrict an action query to all devices.
pub const ANY_DEVICE: sys::VRInputValueHandle_t = sys::k_ulInvalidInputValueHandle;

impl<'c> Input<'c> {
    pub fn raw(&self) -> &'c sys::IVRInput_FnTable {
        self.t
    }

    /// Register the app's action manifest (absolute path to its JSON).
    pub fn set_action_manifest(&self, path: &std::path::Path) -> Result<()> {
        let p = cstring(&path.to_string_lossy())?;
        inpr!(self.SetActionManifestPath(p.as_ptr()))
    }

    /// `/actions/main` → handle.
    pub fn action_set(&self, name: &str) -> Result<sys::VRActionSetHandle_t> {
        let n = cstring(name)?;
        let mut h = 0;
        inpr!(self.GetActionSetHandle(n.as_ptr(), &mut h))?;
        Ok(h)
    }

    /// `/actions/main/in/click` → handle.
    pub fn action(&self, name: &str) -> Result<sys::VRActionHandle_t> {
        let n = cstring(name)?;
        let mut h = 0;
        inpr!(self.GetActionHandle(n.as_ptr(), &mut h))?;
        Ok(h)
    }

    /// `/user/hand/left` → handle.
    pub fn input_source(&self, path: &str) -> Result<sys::VRInputValueHandle_t> {
        let p = cstring(path)?;
        let mut h = 0;
        inpr!(self.GetInputSourceHandle(p.as_ptr(), &mut h))?;
        Ok(h)
    }

    /// Refresh action state for these sets; call once per frame before
    /// reading actions.
    pub fn update(&self, sets: &mut [sys::VRActiveActionSet_t]) -> Result<()> {
        inpr!(self.UpdateActionState(sets.as_mut_ptr(), size_of::<sys::VRActiveActionSet_t>() as u32, sets.len() as u32))
    }

    pub fn digital(&self, action: sys::VRActionHandle_t, device: sys::VRInputValueHandle_t) -> Result<sys::InputDigitalActionData_t> {
        let mut d = sys::InputDigitalActionData_t::default();
        inpr!(self.GetDigitalActionData(action, &mut d, size_of::<sys::InputDigitalActionData_t>() as u32, device))?;
        Ok(d)
    }

    pub fn analog(&self, action: sys::VRActionHandle_t, device: sys::VRInputValueHandle_t) -> Result<sys::InputAnalogActionData_t> {
        let mut d = sys::InputAnalogActionData_t::default();
        inpr!(self.GetAnalogActionData(action, &mut d, size_of::<sys::InputAnalogActionData_t>() as u32, device))?;
        Ok(d)
    }

    pub fn pose(&self, action: sys::VRActionHandle_t, origin: sys::ETrackingUniverseOrigin, seconds_ahead: f32, device: sys::VRInputValueHandle_t) -> Result<sys::InputPoseActionData_t> {
        let mut d = sys::InputPoseActionData_t::default();
        inpr!(self.GetPoseActionDataRelativeToNow(action, origin, seconds_ahead, &mut d, size_of::<sys::InputPoseActionData_t>() as u32, device))?;
        Ok(d)
    }

    pub fn haptic(&self, action: sys::VRActionHandle_t, start_in_s: f32, duration_s: f32, frequency: f32, amplitude: f32, device: sys::VRInputValueHandle_t) -> Result<()> {
        inpr!(self.TriggerHapticVibrationAction(action, start_in_s, duration_s, frequency, amplitude, device))
    }

    /// Open SteamVR's binding editor for this app.
    pub fn open_binding_ui(&self, app_key: Option<&str>, set: sys::VRActionSetHandle_t, on_desktop: bool) -> Result<()> {
        let k = app_key.map(cstring).transpose()?;
        inpr!(self.OpenBindingUI(k.as_ref().map_or(core::ptr::null(), |k| k.as_ptr()), set, ANY_DEVICE, on_desktop))
    }
}

// --------------------------------------------------------------- settings

/// `IVRSettings`: SteamVR's `steamvr.vrsettings`, by section and key.
pub struct Settings<'c> {
    pub(crate) t: &'c sys::IVRSettings_FnTable,
}

macro_rules! set { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRSettings", $($t)*) } }

fn settings_result<T>(v: T, e: sys::EVRSettingsError) -> Result<T> {
    if e == sys::EVRSettingsError::VRSettingsError_None { Ok(v) } else { Err(Error::Settings(e)) }
}

impl<'c> Settings<'c> {
    pub fn raw(&self) -> &'c sys::IVRSettings_FnTable {
        self.t
    }

    pub fn bool(&self, section: &str, key: &str) -> Result<bool> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        let v = set!(self.GetBool(s.as_ptr(), k.as_ptr(), &mut e));
        settings_result(v, e)
    }

    pub fn int32(&self, section: &str, key: &str) -> Result<i32> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        let v = set!(self.GetInt32(s.as_ptr(), k.as_ptr(), &mut e));
        settings_result(v, e)
    }

    pub fn float(&self, section: &str, key: &str) -> Result<f32> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        let v = set!(self.GetFloat(s.as_ptr(), k.as_ptr(), &mut e));
        settings_result(v, e)
    }

    pub fn string(&self, section: &str, key: &str) -> Result<String> {
        let (s, k) = (cstring(section)?, cstring(key)?);
        // GetString reports no needed size; settings values are short.
        let mut buf = vec![0u8; 4096];
        let mut e = sys::EVRSettingsError::VRSettingsError_None;
        set!(self.GetString(s.as_ptr(), k.as_ptr(), buf.as_mut_ptr().cast(), buf.len() as u32, &mut e));
        settings_result((), e)?;
        let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
        Ok(String::from_utf8_lossy(&buf[..end]).into_owned())
    }

    pub fn set_bool(&self, section: &str, key: &str, v: bool) -> Result<()> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.SetBool(s.as_ptr(), k.as_ptr(), v, &mut e));
        settings_result((), e)
    }

    pub fn set_int32(&self, section: &str, key: &str, v: i32) -> Result<()> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.SetInt32(s.as_ptr(), k.as_ptr(), v, &mut e));
        settings_result((), e)
    }

    pub fn set_float(&self, section: &str, key: &str, v: f32) -> Result<()> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.SetFloat(s.as_ptr(), k.as_ptr(), v, &mut e));
        settings_result((), e)
    }

    pub fn set_string(&self, section: &str, key: &str, v: &str) -> Result<()> {
        let (s, k, val, mut e) = (cstring(section)?, cstring(key)?, cstring(v)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.SetString(s.as_ptr(), k.as_ptr(), val.as_ptr(), &mut e));
        settings_result((), e)
    }

    pub fn remove_key(&self, section: &str, key: &str) -> Result<()> {
        let (s, k, mut e) = (cstring(section)?, cstring(key)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.RemoveKeyInSection(s.as_ptr(), k.as_ptr(), &mut e));
        settings_result((), e)
    }

    pub fn remove_section(&self, section: &str) -> Result<()> {
        let (s, mut e) = (cstring(section)?, sys::EVRSettingsError::VRSettingsError_None);
        set!(self.RemoveSection(s.as_ptr(), &mut e));
        settings_result((), e)
    }
}

// -------------------------------------------------------------- chaperone

/// `IVRChaperone`: the live play area and boundary.
pub struct Chaperone<'c> {
    pub(crate) t: &'c sys::IVRChaperone_FnTable,
}

macro_rules! chap { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRChaperone", $($t)*) } }

impl<'c> Chaperone<'c> {
    pub fn raw(&self) -> &'c sys::IVRChaperone_FnTable {
        self.t
    }

    pub fn calibration_state(&self) -> Result<sys::ChaperoneCalibrationState> {
        Ok(chap!(self.GetCalibrationState()))
    }

    /// Play area `(x, z)` in meters, if set up.
    pub fn play_area_size(&self) -> Result<Option<(f32, f32)>> {
        let (mut x, mut z) = (0.0, 0.0);
        Ok(chap!(self.GetPlayAreaSize(&mut x, &mut z)).then_some((x, z)))
    }

    /// Play area corners in standing space, if set up.
    pub fn play_area_rect(&self) -> Result<Option<sys::HmdQuad_t>> {
        let mut q = sys::HmdQuad_t::default();
        Ok(chap!(self.GetPlayAreaRect(&mut q)).then_some(q))
    }

    /// Re-read chaperone data after another app changed it.
    pub fn reload(&self) -> Result<()> {
        chap!(self.ReloadInfo());
        Ok(())
    }

    pub fn are_bounds_visible(&self) -> Result<bool> {
        Ok(chap!(self.AreBoundsVisible()))
    }

    pub fn force_bounds_visible(&self, on: bool) -> Result<()> {
        chap!(self.ForceBoundsVisible(on));
        Ok(())
    }

    /// Recenter: make the current headset pose the origin of `origin`.
    pub fn reset_zero_pose(&self, origin: sys::ETrackingUniverseOrigin) -> Result<()> {
        chap!(self.ResetZeroPose(origin));
        Ok(())
    }
}

// --------------------------------------------------------- chaperone setup

/// `IVRChaperoneSetup`: edit the playspace. Changes go to a *working copy*
/// that you then commit (or revert).
///
/// Typical move of the playspace:
/// ```no_run
/// # let vr = rsvr_openvr::Context::init(rsvr_openvr::AppType::Utility)?;
/// let setup = vr.chaperone_setup()?;
/// setup.revert_working_copy()?;
/// let mut pose = setup.working_standing_zero_pose()?.unwrap();
/// pose.m[0][3] += 0.5; // half a meter along X
/// setup.set_working_standing_zero_pose(&pose)?;
/// setup.commit(rsvr_openvr::sys::EChaperoneConfigFile::EChaperoneConfigFile_Live)?;
/// # Ok::<(), rsvr_openvr::Error>(())
/// ```
pub struct ChaperoneSetup<'c> {
    pub(crate) t: &'c sys::IVRChaperoneSetup_FnTable,
}

macro_rules! cs { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRChaperoneSetup", $($t)*) } }

impl<'c> ChaperoneSetup<'c> {
    pub fn raw(&self) -> &'c sys::IVRChaperoneSetup_FnTable {
        self.t
    }

    /// Commit the working copy to the live (or temp) chaperone.
    pub fn commit(&self, file: sys::EChaperoneConfigFile) -> Result<()> {
        if cs!(self.CommitWorkingCopy(file)) { Ok(()) } else { Err(Error::Failed { interface: "IVRChaperoneSetup", method: "CommitWorkingCopy" }) }
    }

    /// Discard working-copy edits; reload it from the live data.
    pub fn revert_working_copy(&self) -> Result<()> {
        cs!(self.RevertWorkingCopy());
        Ok(())
    }

    /// Re-read the live data from disk (after another app wrote it).
    pub fn reload_from_disk(&self, file: sys::EChaperoneConfigFile) -> Result<()> {
        cs!(self.ReloadFromDisk(file));
        Ok(())
    }

    pub fn working_play_area_size(&self) -> Result<Option<(f32, f32)>> {
        let (mut x, mut z) = (0.0, 0.0);
        Ok(cs!(self.GetWorkingPlayAreaSize(&mut x, &mut z)).then_some((x, z)))
    }

    pub fn set_working_play_area_size(&self, x: f32, z: f32) -> Result<()> {
        cs!(self.SetWorkingPlayAreaSize(x, z));
        Ok(())
    }

    pub fn working_play_area_rect(&self) -> Result<Option<sys::HmdQuad_t>> {
        let mut q = sys::HmdQuad_t::default();
        Ok(cs!(self.GetWorkingPlayAreaRect(&mut q)).then_some(q))
    }

    /// Where the standing origin sits in raw (driver) space.
    pub fn working_standing_zero_pose(&self) -> Result<Option<sys::HmdMatrix34_t>> {
        let mut m = sys::HmdMatrix34_t::default();
        Ok(cs!(self.GetWorkingStandingZeroPoseToRawTrackingPose(&mut m)).then_some(m))
    }

    pub fn set_working_standing_zero_pose(&self, m: &sys::HmdMatrix34_t) -> Result<()> {
        cs!(self.SetWorkingStandingZeroPoseToRawTrackingPose(m));
        Ok(())
    }

    pub fn working_seated_zero_pose(&self) -> Result<Option<sys::HmdMatrix34_t>> {
        let mut m = sys::HmdMatrix34_t::default();
        Ok(cs!(self.GetWorkingSeatedZeroPoseToRawTrackingPose(&mut m)).then_some(m))
    }

    pub fn set_working_seated_zero_pose(&self, m: &sys::HmdMatrix34_t) -> Result<()> {
        cs!(self.SetWorkingSeatedZeroPoseToRawTrackingPose(m));
        Ok(())
    }

    /// The boundary walls of the working copy, as quads.
    pub fn working_collision_bounds(&self) -> Result<Vec<sys::HmdQuad_t>> {
        let mut n = 0u32;
        cs!(self.GetWorkingCollisionBoundsInfo(core::ptr::null_mut(), &mut n));
        let mut v = vec![sys::HmdQuad_t::default(); n as usize];
        if n > 0 && !cs!(self.GetWorkingCollisionBoundsInfo(v.as_mut_ptr(), &mut n)) {
            return Err(Error::Failed { interface: "IVRChaperoneSetup", method: "GetWorkingCollisionBoundsInfo" });
        }
        v.truncate(n as usize);
        Ok(v)
    }

    pub fn set_working_collision_bounds(&self, quads: &mut [sys::HmdQuad_t]) -> Result<()> {
        cs!(self.SetWorkingCollisionBoundsInfo(quads.as_mut_ptr(), quads.len() as u32));
        Ok(())
    }

    /// Show the working copy's boundary in the headset before committing.
    pub fn show_preview(&self) -> Result<()> {
        cs!(self.ShowWorkingSetPreview());
        Ok(())
    }

    pub fn hide_preview(&self) -> Result<()> {
        cs!(self.HideWorkingSetPreview());
        Ok(())
    }
}

// ----------------------------------------------------------- applications

/// `IVRApplications`: app manifests, auto-launch, app identity.
pub struct Applications<'c> {
    pub(crate) t: &'c sys::IVRApplications_FnTable,
}

macro_rules! app { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRApplications", $($t)*) } }
macro_rules! appr { ($($t:tt)*) => { check!(app!($($t)*), Application, sys::EVRApplicationError::VRApplicationError_None) } }

impl<'c> Applications<'c> {
    pub fn raw(&self) -> &'c sys::IVRApplications_FnTable {
        self.t
    }

    /// Register a `.vrmanifest` (absolute path). `temporary` = until SteamVR
    /// restarts.
    pub fn add_manifest(&self, path: &std::path::Path, temporary: bool) -> Result<()> {
        let p = cstring(&path.to_string_lossy())?;
        appr!(self.AddApplicationManifest(p.as_ptr(), temporary))
    }

    pub fn is_installed(&self, app_key: &str) -> Result<bool> {
        let k = cstring(app_key)?;
        Ok(app!(self.IsApplicationInstalled(k.as_ptr())))
    }

    pub fn auto_launch(&self, app_key: &str) -> Result<bool> {
        let k = cstring(app_key)?;
        Ok(app!(self.GetApplicationAutoLaunch(k.as_ptr())))
    }

    pub fn set_auto_launch(&self, app_key: &str, on: bool) -> Result<()> {
        let k = cstring(app_key)?;
        appr!(self.SetApplicationAutoLaunch(k.as_ptr(), on))
    }

    /// Tell SteamVR which app key a process is (for processes it didn't
    /// launch itself).
    pub fn identify(&self, pid: u32, app_key: &str) -> Result<()> {
        let k = cstring(app_key)?;
        appr!(self.IdentifyApplication(pid, k.as_ptr()))
    }

    /// The app key of a running process, if SteamVR knows it.
    pub fn key_for_process(&self, pid: u32) -> Result<Option<String>> {
        let mut buf = [0u8; sys::k_unMaxApplicationKeyLength as usize];
        match app!(self.GetApplicationKeyByProcessId(pid, buf.as_mut_ptr().cast(), buf.len() as u32)) {
            sys::EVRApplicationError::VRApplicationError_None => {
                let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
                Ok(Some(String::from_utf8_lossy(&buf[..end]).into_owned()))
            }
            sys::EVRApplicationError::VRApplicationError_NoApplication | sys::EVRApplicationError::VRApplicationError_UnknownApplication => Ok(None),
            e => Err(Error::Application(e)),
        }
    }

    pub fn property_string(&self, app_key: &str, p: sys::EVRApplicationProperty) -> Result<String> {
        let k = cstring(app_key)?;
        read_string(|buf, len| {
            let mut e = sys::EVRApplicationError::VRApplicationError_None;
            let n = app!(self.GetApplicationPropertyString(k.as_ptr(), p, buf, len, &mut e));
            match e {
                sys::EVRApplicationError::VRApplicationError_None | sys::EVRApplicationError::VRApplicationError_BufferTooSmall => Ok(n),
                e => Err(Error::Application(e)),
            }
        })
    }
}
