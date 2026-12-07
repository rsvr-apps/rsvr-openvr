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
/// let hmd = vr.system()?.get_string_tracked_device_property(rsvr_openvr::HMD, rsvr_openvr::sys::ETrackedDeviceProperty::Prop_ModelNumber_String)?;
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

    /// Any interface wrapper, including legacy versions:
    /// `ctx.get::<rsvr_openvr::legacy::v1_14_15::Overlay>()`. The latest
    /// interfaces also have named accessors (`ctx.overlay()`, ...).
    pub fn get<'c, W: Wrapper<'c>>(&'c self) -> Result<W> {
        Ok(W::from_table(self.raw::<W::Iface>()?, self))
    }
}

/// A safe interface wrapper (generated for every interface).
pub trait Wrapper<'c>: Sized {
    type Iface: Interface;
    fn from_table(t: &'c <Self::Iface as Interface>::FnTable, ctx: &'c Context) -> Self;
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
