use crate::error::{Error, Result};
use crate::sys::{self, Interface, Runtime};
use core::cell::RefCell;
use core::ffi::{CStr, c_void};
use core::marker::PhantomData;
use core::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

static LIVE: AtomicBool = AtomicBool::new(false);

/// What kind of OpenVR application this is. Decides how SteamVR treats it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AppType {
    /// A game that renders the scene. Only one runs at a time.
    Scene,
    /// Overlays and dashboard tools (RSOverlay, XSOverlay). Starts SteamVR
    /// if it isn't running.
    Overlay,
    /// Like `Overlay`, but never starts SteamVR: init fails with
    /// `VRInitError_Init_NoServerForBackgroundApp` when it isn't running.
    Background,
    /// Settings and tools that don't render (e.g. a room-setup editor).
    Utility,
    /// Any other `EVRApplicationType`.
    Other(sys::EVRApplicationType),
}

impl AppType {
    pub fn raw(self) -> sys::EVRApplicationType {
        match self {
            AppType::Scene => sys::EVRApplicationType::VRApplication_Scene,
            AppType::Overlay => sys::EVRApplicationType::VRApplication_Overlay,
            AppType::Background => sys::EVRApplicationType::VRApplication_Background,
            AppType::Utility => sys::EVRApplicationType::VRApplication_Utility,
            AppType::Other(t) => t,
        }
    }
}

/// A live connection to the OpenVR runtime. Shuts down on drop.
///
/// OpenVR is process-global, so only one `Context` can exist at a time.
/// Interfaces (`system()`, `overlay()`, ...) borrow the context, so none of
/// them can outlive the connection.
///
/// ```no_run
/// use rsvr_openvr::{AppType, Context};
/// let vr = Context::init(AppType::Background)?;
/// let hmd = vr.system()?.string_property(0, rsvr_openvr::sys::ETrackedDeviceProperty::Prop_ModelNumber_String)?;
/// println!("headset: {hmd}");
/// # Ok::<(), rsvr_openvr::Error>(())
/// ```
pub struct Context {
    rt: Runtime,
    tables: RefCell<Vec<(&'static CStr, NonNull<c_void>)>>,
    // OpenVR doesn't document its client as thread-safe: keep it on one thread.
    _not_sync: PhantomData<*const ()>,
}

impl Context {
    /// Load `openvr_api` (see [`sys::Runtime::load`]) and connect.
    pub fn init(app: AppType) -> Result<Self> {
        Self::init_with(Runtime::load()?, app)
    }

    /// Connect through an already loaded runtime, or a test backend such as
    /// the `mock` feature's [`MockRuntime`](crate::mock::MockRuntime).
    pub fn init_with(rt: Runtime, app: AppType) -> Result<Self> {
        if LIVE.swap(true, Ordering::AcqRel) {
            return Err(Error::AlreadyInitialized);
        }
        // SAFETY: LIVE guarantees no other init is outstanding.
        if let Err(e) = unsafe { rt.init(app.raw(), None) } {
            LIVE.store(false, Ordering::Release);
            return Err(Error::Init(e));
        }
        Ok(Self { rt, tables: RefCell::new(Vec::new()), _not_sync: PhantomData })
    }

    /// The loaded library (path, init-error descriptions, ...).
    pub fn runtime(&self) -> &Runtime {
        &self.rt
    }

    /// The raw function table of any interface, for the parts of OpenVR the
    /// safe API doesn't cover yet. Every table entry is `unsafe` to call.
    ///
    /// ```no_run
    /// # let vr = rsvr_openvr::Context::init(rsvr_openvr::AppType::Background)?;
    /// let shots = vr.raw::<rsvr_openvr::sys::IVRScreenshots>()?;
    /// # Ok::<(), rsvr_openvr::Error>(())
    /// ```
    pub fn raw<I: Interface>(&self) -> Result<&I::FnTable> {
        let mut tables = self.tables.borrow_mut();
        let p = match tables.iter().find(|(n, _)| *n == I::FN_TABLE) {
            Some((_, p)) => *p,
            None => {
                // SAFETY: we are between init and shutdown.
                let p = unsafe { self.rt.generic_interface(I::FN_TABLE) }.map_err(|error| Error::InterfaceUnavailable { interface: iface_name::<I>(), error })?;
                tables.push((I::FN_TABLE, p));
                p
            }
        };
        // SAFETY: the runtime returned this table for I's FnTable name; it
        // stays valid until shutdown, which needs `self` by value.
        Ok(unsafe { p.cast::<I::FnTable>().as_ref() })
    }

    pub fn system(&self) -> Result<crate::System<'_>> {
        Ok(crate::System { t: self.raw::<sys::IVRSystem>()? })
    }

    pub fn overlay(&self) -> Result<crate::Overlay<'_>> {
        Ok(crate::Overlay { t: self.raw::<sys::IVROverlay>()?, ctx: self })
    }

    pub fn compositor(&self) -> Result<crate::Compositor<'_>> {
        Ok(crate::Compositor { t: self.raw::<sys::IVRCompositor>()? })
    }

    pub fn input(&self) -> Result<crate::Input<'_>> {
        Ok(crate::Input { t: self.raw::<sys::IVRInput>()? })
    }

    pub fn settings(&self) -> Result<crate::Settings<'_>> {
        Ok(crate::Settings { t: self.raw::<sys::IVRSettings>()? })
    }

    pub fn chaperone(&self) -> Result<crate::Chaperone<'_>> {
        Ok(crate::Chaperone { t: self.raw::<sys::IVRChaperone>()? })
    }

    pub fn chaperone_setup(&self) -> Result<crate::ChaperoneSetup<'_>> {
        Ok(crate::ChaperoneSetup { t: self.raw::<sys::IVRChaperoneSetup>()? })
    }

    pub fn applications(&self) -> Result<crate::Applications<'_>> {
        Ok(crate::Applications { t: self.raw::<sys::IVRApplications>()? })
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: every interface borrows `self`, so none is in use.
        unsafe { self.rt.shutdown() };
        LIVE.store(false, Ordering::Release);
    }
}

fn iface_name<I: Interface>() -> &'static str {
    I::VERSION.to_str().unwrap_or("interface")
}

/// Call a function-table entry, turning a missing entry into
/// [`Error::Unsupported`]. Only for use inside interface wrappers.
macro_rules! call {
    ($t:expr, $iface:literal, $m:ident ( $($a:expr),* $(,)? )) => {{
        match $t.$m {
            // SAFETY: the table is the runtime's own for this interface and
            // outlives the borrow; arguments are valid for the call.
            Some(f) => unsafe { f($($a),*) },
            None => return Err($crate::Error::Unsupported { interface: $iface, method: stringify!($m) }),
        }
    }};
}
pub(crate) use call;

/// Read a C string an OpenVR call writes into a caller buffer, retrying with
/// the size it asks for. `f(buf, len)` returns the size needed incl. NUL.
pub(crate) fn read_string(mut f: impl FnMut(*mut core::ffi::c_char, u32) -> Result<u32>) -> Result<String> {
    let mut buf = vec![0u8; 256];
    loop {
        let need = f(buf.as_mut_ptr().cast(), buf.len() as u32)? as usize;
        if need <= buf.len() {
            let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
            buf.truncate(end);
            return Ok(String::from_utf8_lossy(&buf).into_owned());
        }
        buf = vec![0u8; need];
    }
}

pub(crate) fn cstring(s: &str) -> Result<std::ffi::CString> {
    Ok(std::ffi::CString::new(s)?)
}
