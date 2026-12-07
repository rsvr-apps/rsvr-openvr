# rsvr-openvr

**Complete, safe, documented OpenVR (SteamVR) for Rust.**

Free · MIT OR Apache-2.0 · Windows and Linux · used by [RSOverlay](https://github.com/rsvr-apps/RSOverlay), [RSPlayspace](https://github.com/rsvr-apps/RSPlayspace) and [RSFaceTracking](https://github.com/rsvr-apps/RSFaceTracking)

> Early, not on crates.io yet. Every method of every interface has a safe wrapper; the hand-tuned extras (device lists, events, overlay-relative placement) grow as the RS apps need them.

## Why

The existing Rust OpenVR crates cover a slice of the API: no playspace editing, a handful of overlay calls, and a static link to Valve's SDK. rsvr-openvr is built for tools that work *around* games, the part of OpenVR that OpenXR doesn't have: overlays, the dashboard, playspace and chaperone, device properties, settings.

| | |
|---|---|
| **Complete** | All 24 interfaces, 396 methods, 105 structs and 82 enums of OpenVR SDK 2.15.6, generated from Valve's own `openvr_api.json`. |
| **Verified** | Every struct's size, alignment and field offsets are checked against MSVC compiling Valve's headers. Method order is checked against Valve's C function tables. |
| **Older interfaces too** | SDK 1.14.15 is included for interface versions Valve dropped, e.g. `IVROverlay_024` with overlay-relative placement. |
| **Nothing to link** | `openvr_api` is loaded at runtime, from SteamVR's own install. Builds work without the SDK or SteamVR. |
| **Testable without a headset** | The `mock` feature is an in-process fake SteamVR: devices, overlays, settings, playspace and events, inspectable from tests. |
| **Safe everywhere** | Every method of every interface, latest and legacy, has a generated safe wrapper: strings in and out, slices, out-params as return values, error codes as `Result`. Only the 25 methods that take raw buffers or GPU handles are `unsafe`. |
| **Searchable docs** | [`docs/api/`](docs/api/README.md): one Markdown file per interface with the Rust signature, the C++ signature and Valve's comment for each method, plus every enum value and struct field. Built for `grep` and for agents. |

## Crates

- **`rsvr-openvr`**: the safe layer. Start here.
- **`rsvr-openvr-sys`**: the raw generated bindings and the library loader.

## Example

```rust
use rsvr_openvr::{AppType, Context, math, sys};

let vr = Context::init(AppType::Overlay)?;
let overlay = vr.overlay()?;
let h = overlay.create_overlay("com.example.hello", "Hello")?;
overlay.set_overlay_width_in_meters(h, 0.5)?;
overlay.set_overlay_transform_absolute(
    h,
    sys::ETrackingUniverseOrigin::TrackingUniverseStanding,
    &math::translation(0.0, 1.5, -1.0),
)?;
overlay.set_overlay_from_file(h, "C:/path/hello.png")?;
overlay.show_overlay(h)?;
```

Moving the playspace:

```rust
let setup = vr.chaperone_setup()?;
setup.revert_working_copy()?;
let mut pose = setup.get_working_standing_zero_pose_to_raw_tracking_pose()?.unwrap();
pose.m[0][3] += 0.5;
setup.set_working_standing_zero_pose_to_raw_tracking_pose(&pose)?;
setup.commit_working_copy(sys::EChaperoneConfigFile::EChaperoneConfigFile_Live)?;
```

Method names are Valve's in snake_case (`GetOverlayKey` → `get_overlay_key`), and each carries `#[doc(alias = "GetOverlayKey")]`, so searching either name works. Interface versions Valve dropped are one call away:

```rust
use rsvr_openvr::legacy::v1_14_15;
let old = vr.get::<v1_14_15::Overlay>()?; // IVROverlay_024
let table = vr.raw::<sys::IVRScreenshots>()?; // or the C function table itself
```

Testing without a headset:

```rust
use rsvr_openvr::mock::{MockDevice, MockRuntime};

let mock = MockRuntime::new();
mock.with(|s| s.devices.push(MockDevice::hmd("Index")));
let vr = Context::init_with(mock.runtime(), AppType::Overlay)?;
// ... run your code ...
mock.with(|s| assert!(s.overlay_by_key("com.example.hello").unwrap().visible));
```

Run `cargo run -p rsvr-openvr --example devices` to list your tracked devices. It connects as a background app, so it never starts SteamVR.

## Regenerating

```
cargo xtask gen      # sdk/ -> sys bindings, safe layer (crates/rsvr-openvr/src/api/) and docs/api/
cargo xtask layout   # MSVC layout probe -> crates/rsvr-openvr-sys/tests/layout_*.rs (Windows, needs Visual Studio)
```

To move to a new SDK: replace `sdk/openvr_api.json`, `sdk/openvr.h`, `sdk/openvr_capi.h` and `sdk/VERSION` with the files from Valve's release tag. Then run both commands and `cargo test`. To keep an interface version a new SDK drops, add that SDK under `sdk/legacy/<tag>/`.

## License

MIT OR Apache-2.0. The files in `sdk/` are Valve's, under their BSD-3-Clause license (`sdk/LICENSE-openvr`); `rsvr-openvr-sys` is generated from them.

OpenVR and SteamVR are trademarks of Valve Corporation. This project is not affiliated with Valve.
