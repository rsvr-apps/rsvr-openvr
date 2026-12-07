//! Complete, safe, documented OpenVR for Rust.
//!
//! ```no_run
//! use rsvr_openvr::{AppType, Context, math, sys};
//!
//! let vr = Context::init(AppType::Overlay)?;
//! let overlay = vr.overlay()?;
//! let h = overlay.create_overlay("com.example.hello", "Hello")?;
//! overlay.set_overlay_width_in_meters(h, 0.5)?;
//! overlay.set_overlay_transform_absolute(
//!     h,
//!     sys::ETrackingUniverseOrigin::TrackingUniverseStanding,
//!     &math::translation(0.0, 1.5, -1.0),
//! )?;
//! overlay.set_overlay_from_file(h, "C:/hello.png")?;
//! overlay.show_overlay(h)?;
//! # Ok::<(), rsvr_openvr::Error>(())
//! ```
//!
//! # How the API maps to OpenVR
//!
//! Every method of every OpenVR interface has a generated safe wrapper,
//! named after Valve's in `snake_case` (`GetTrackedDeviceClass` →
//! [`System::get_tracked_device_class`]; rustdoc search finds both names).
//!
//! - [`Context`] is the connection (one per process, shuts down on drop).
//!   `ctx.system()`, `ctx.overlay()`, ... return interface wrappers that
//!   borrow it; `ctx.get::<legacy::v1_14_15::Overlay>()` reaches older
//!   interface versions.
//! - `const char *` → `&str`; output pointers → return values; annotated
//!   string buffers → `String` (retried with the size OpenVR asks for);
//!   arrays → slices; struct-size arguments are filled in for you.
//! - Error codes → [`Result`]; `bool` + outputs → `Option` (`false` = `None`).
//! - Methods that take raw GPU or memory pointers stay `unsafe`.
//! - Types are [`sys`]'s, named as in Valve's headers.
//!
//! The full reference, greppable, is in the repository's `docs/api/`.
//!
//! # Testing without a headset
//!
//! With the `mock` feature, `mock::MockRuntime` is an in-process fake
//! SteamVR: devices, overlays, settings, chaperone and events, inspectable
//! from the test.

pub use rsvr_openvr_sys as sys;

mod api;
mod api_support;
mod context;
mod error;
mod event;
mod ext;
pub mod math;
#[cfg(feature = "mock")]
pub mod mock;

pub use api::latest::*;
pub use api::legacy;
pub use context::{AppType, Context, Wrapper};
pub use error::{Error, Result};
pub use event::Event;
pub use ext::{ANY_DEVICE, DeviceIndex, HMD, MAX_DEVICES};
