use crate::sys;

/// Everything that can go wrong talking to OpenVR.
///
/// Each OpenVR interface reports failures with its own error enum; they are
/// kept as-is (with their SDK names in `Debug`) so they match Valve's docs.
#[derive(Debug)]
pub enum Error {
    /// `openvr_api` could not be loaded (SteamVR not installed?).
    Load(sys::LoadError),
    /// Another [`Context`](crate::Context) is alive. OpenVR is process-global.
    AlreadyInitialized,
    /// `VR_Init` failed. [`Error::hint`] has a user-facing explanation.
    Init(sys::EVRInitError),
    /// The runtime doesn't offer this interface version (SteamVR too old?).
    InterfaceUnavailable { interface: &'static str, error: sys::EVRInitError },
    /// The runtime's function table lacks this method (test backends only;
    /// SteamVR fills every entry).
    Unsupported { interface: &'static str, method: &'static str },
    Overlay(sys::EVROverlayError),
    Property(sys::ETrackedPropertyError),
    Settings(sys::EVRSettingsError),
    Input(sys::EVRInputError),
    Application(sys::EVRApplicationError),
    Compositor(sys::EVRCompositorError),
    /// A boolean-returning OpenVR call said no, e.g. `CommitWorkingCopy`.
    Failed { interface: &'static str, method: &'static str },
    /// A string argument contained a NUL byte.
    Nul(std::ffi::NulError),
}

pub type Result<T, E = Error> = core::result::Result<T, E>;

impl Error {
    /// A plain-language explanation for the init errors users actually hit,
    /// suitable for showing in an app's UI.
    pub fn hint(&self) -> Option<&'static str> {
        let Error::Init(e) = self else { return None };
        Some(match e.0 {
            108 => "no headset found: is it plugged in and powered on?",
            110 => "SteamVR isn't running: start SteamVR first",
            126 => "headset not detected by SteamVR",
            200 => "headset driver failed to load",
            205 => "headset is in use by another runtime",
            206 => "headset needs room setup: run SteamVR room setup",
            208 | 213 => "headset display not found: check the cable / display port",
            215 => "wireless headset not connected: wake it or reconnect it, then retry",
            301 => "SteamVR is still starting up: retry in a moment",
            _ => return None,
        })
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Load(e) => write!(f, "{e}"),
            Error::AlreadyInitialized => write!(f, "OpenVR is already initialized in this process"),
            Error::Init(e) => {
                write!(f, "OpenVR init failed: {e:?}")?;
                if let Some(h) = self.hint() {
                    write!(f, " ({h})")?;
                }
                Ok(())
            }
            Error::InterfaceUnavailable { interface, error } => write!(f, "{interface} unavailable: {error:?}"),
            Error::Unsupported { interface, method } => write!(f, "{interface}::{method} is not implemented by this runtime"),
            Error::Overlay(e) => write!(f, "overlay error: {e:?}"),
            Error::Property(e) => write!(f, "tracked property error: {e:?}"),
            Error::Settings(e) => write!(f, "settings error: {e:?}"),
            Error::Input(e) => write!(f, "input error: {e:?}"),
            Error::Application(e) => write!(f, "applications error: {e:?}"),
            Error::Compositor(e) => write!(f, "compositor error: {e:?}"),
            Error::Failed { interface, method } => write!(f, "{interface}::{method} failed"),
            Error::Nul(e) => write!(f, "string argument contains NUL: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Load(e) => Some(e),
            Error::Nul(e) => Some(e),
            _ => None,
        }
    }
}

impl From<sys::LoadError> for Error {
    fn from(e: sys::LoadError) -> Self {
        Error::Load(e)
    }
}

impl From<std::ffi::NulError> for Error {
    fn from(e: std::ffi::NulError) -> Self {
        Error::Nul(e)
    }
}

/// `Ok` for an interface's "none" error value, else wrap it.
macro_rules! check {
    ($e:expr, $variant:ident, $none:expr) => {{
        let e = $e;
        if e == $none { Ok(()) } else { Err($crate::Error::$variant(e)) }
    }};
}
pub(crate) use check;
