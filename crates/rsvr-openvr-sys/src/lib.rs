//! Complete raw OpenVR bindings, generated from Valve's SDK.
//!
//! - Every interface, struct, union, enum and constant of the OpenVR SDK
//!   named in [`SDK_VERSION`], under Valve's own names, so the SDK headers and
//!   Valve's wiki apply as-is.
//! - Interfaces are C function tables (`IVRSystem_FnTable` etc.); fetch one
//!   with [`Runtime::fn_table`]. Each entry carries Valve's doc comment.
//! - Enums are `#[repr(transparent)]` newtypes over `i32` with associated
//!   constants (`EVRInitError::VRInitError_None`) and a `name()`, so a value
//!   from a newer runtime can never be undefined behaviour.
//! - C++ derived structs embed their base as a `base` field (C++ puts the
//!   derived fields after the base's tail padding; flattening would not).
//! - Struct layouts are checked against MSVC in `tests/layout_windows_x64.rs`.
//! - `openvr_api` is loaded at runtime (see [`Runtime::load`]): nothing to
//!   link, and builds work without an SDK or SteamVR installed.
//! - [`legacy`] has complete older SDKs for interface versions the latest
//!   dropped (e.g. `legacy::v1_14_15::IVROverlay` is `IVROverlay_024`, which
//!   still has `SetOverlayTransformOverlayRelative`).
//!
//! This crate is all `unsafe`. The `rsvr-openvr` crate is the safe layer.

mod generated;
pub mod legacy;
mod runtime;

pub use generated::*;
pub use runtime::*;
