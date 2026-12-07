# rsvr-openvr

**Complete, safe, documented OpenVR (SteamVR) for Rust.**

Free · MIT OR Apache-2.0 · Windows and Linux · used by [RSOverlay](https://github.com/rsvr-apps/RSOverlay), [RSPlayspace](https://github.com/rsvr-apps/RSPlayspace) and [RSFaceTracking](https://github.com/rsvr-apps/RSFaceTracking)

> Early. The raw bindings are complete; the safe layer covers what overlay, playspace and tracking tools need and grows from there.

## Why

The existing Rust OpenVR crates cover a slice of the API: no playspace editing, a handful of overlay calls, and a static link to Valve's SDK. rsvr-openvr is built for tools that work *around* games, the part of OpenVR that OpenXR doesn't have: overlays, the dashboard, playspace and chaperone, device properties, settings.

| | |
|---|---|
| **Complete** | All 24 interfaces, 396 methods, 105 structs and 82 enums of OpenVR SDK 2.15.6, generated from Valve's own `openvr_api.json`. |
| **Verified** | Every struct's size, alignment and field offsets are checked against MSVC compiling Valve's headers. Method order is checked against Valve's C function tables. |
| **Older interfaces too** | SDK 1.14.15 is included for interface versions Valve dropped, e.g. `IVROverlay_024` with overlay-relative placement. |
| **Nothing to link** | `openvr_api` is loaded at runtime, from SteamVR's own install. Builds work without the SDK or SteamVR. |
| **Testable without a headset** | The `mock` feature is an in-process fake SteamVR: devices, overlays, settings, playspace and events, inspectable from tests. |
| **Documented** | Valve's doc comment on each method, plus what SteamVR actually does where it matters. |

## Crates

- **`rsvr-openvr`**: the safe layer. Start here.
- **`rsvr-openvr-sys`**: the raw generated bindings and the library loader.

## Example

```rust
use rsvr_openvr::{AppType, Context, Placement, math, sys};

let vr = Context::init(AppType::Overlay)?;
let overlay = vr.overlay()?;
let h = overlay.create("com.example.hello", "Hello")?;
overlay.set_width(h, 0.5)?;
overlay.set_placement(h, Placement::Absolute(
    sys::ETrackingUniverseOrigin::TrackingUniverseStanding,
    math::translation(0.0, 1.5, -1.0),
))?;
overlay.set_from_file(h, "hello.png".as_ref())?;
overlay.show(h)?;
```

Moving the playspace:

```rust
let setup = vr.chaperone_setup()?;
setup.revert_working_copy()?;
let mut pose = setup.working_standing_zero_pose()?.unwrap();
pose.m[0][3] += 0.5;
setup.set_working_standing_zero_pose(&pose)?;
setup.commit(sys::EChaperoneConfigFile::EChaperoneConfigFile_Live)?;
```

Anything the safe layer doesn't wrap yet is one call away, with the same lifetime guarantees:

```rust
let screenshots = vr.raw::<sys::IVRScreenshots>()?; // the C function table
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
cargo xtask gen      # sdk/ -> crates/rsvr-openvr-sys/src/{generated.rs, legacy/}
cargo xtask layout   # MSVC layout probe -> crates/rsvr-openvr-sys/tests/layout_*.rs (Windows, needs Visual Studio)
```

To move to a new SDK: replace `sdk/openvr_api.json`, `sdk/openvr.h`, `sdk/openvr_capi.h` and `sdk/VERSION` with the files from Valve's release tag. Then run both commands and `cargo test`. To keep an interface version a new SDK drops, add that SDK under `sdk/legacy/<tag>/`.

## License

MIT OR Apache-2.0. The files in `sdk/` are Valve's, under their BSD-3-Clause license (`sdk/LICENSE-openvr`); `rsvr-openvr-sys` is generated from them.

OpenVR and SteamVR are trademarks of Valve Corporation. This project is not affiliated with Valve.
