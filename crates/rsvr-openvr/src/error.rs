//! `Error` itself is generated (`api/errors.rs`): one variant per OpenVR
//! error enum. This file adds the hand-written parts.

pub use crate::api::errors::Error;
use crate::sys;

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
