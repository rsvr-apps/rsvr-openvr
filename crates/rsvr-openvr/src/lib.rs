//! Safe, documented OpenVR for Rust.
//!
//! ```no_run
//! use rsvr_openvr::{AppType, Context, Placement, math, sys};
//!
//! let vr = Context::init(AppType::Overlay)?;
//! let overlay = vr.overlay()?;
//! let h = overlay.create("com.example.hello", "Hello")?;
//! overlay.set_width(h, 0.5)?;
//! overlay.set_placement(h, Placement::Absolute(
//!     sys::ETrackingUniverseOrigin::TrackingUniverseStanding,
//!     math::translation(0.0, 1.5, -1.0),
//! ))?;
//! overlay.set_from_file(h, "hello.png".as_ref())?;
//! overlay.show(h)?;
//! # Ok::<(), rsvr_openvr::Error>(())
//! ```
//!
//! # Layout
//!
//! - [`Context`] is the connection; one per process, shuts down on drop.
//! - Interfaces borrow it: [`Context::system`], [`Context::overlay`],
//!   [`Context::compositor`], [`Context::input`], [`Context::settings`],
//!   [`Context::chaperone`], [`Context::chaperone_setup`],
//!   [`Context::applications`].
//! - Everything else in OpenVR is one call away: [`Context::raw`] returns any
//!   interface's function table from [`sys`], and every wrapper has `raw()`.
//! - Every call returns [`Result`]. Errors keep OpenVR's own error enums,
//!   which print their SDK names (`EVROverlayError::VROverlayError_UnknownOverlay`).
//! - Types are [`sys`]'s generated ones, named as in Valve's headers.
//!
//! # Testing without a headset
//!
//! With the `mock` feature, `mock::MockRuntime` is an in-process fake
//! SteamVR: devices, overlays, settings, chaperone and events, inspectable
//! from the test.

pub use rsvr_openvr_sys as sys;

mod context;
mod error;
mod event;
pub mod math;
#[cfg(feature = "mock")]
pub mod mock;
mod others;
mod overlay;
mod system;

pub use context::{AppType, Context};
pub use error::{Error, Result};
pub use event::Event;
pub use others::{ANY_DEVICE, Applications, Chaperone, ChaperoneSetup, Compositor, Input, Settings};
pub use overlay::{Overlay, OverlayHandle, Placement};
pub use system::{DeviceIndex, HMD, MAX_DEVICES, System};
