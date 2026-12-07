# Working on rsvr-openvr (for AI agents and humans)

## Map

- `sdk/`: Valve's OpenVR SDK files (do not edit). `sdk/legacy/<tag>/`: older SDKs kept for interface versions the latest dropped.
- `xtask/`: the generator. `cargo xtask gen` writes `crates/rsvr-openvr-sys/src/generated.rs` and `src/legacy/*.rs`; `cargo xtask layout` writes `crates/rsvr-openvr-sys/tests/layout_*.rs` (Windows + Visual Studio).
- `crates/rsvr-openvr-sys/`: generated bindings + `runtime.rs` (loads `openvr_api`, entry points).
- `crates/rsvr-openvr/`: safe layer. `context.rs` (connection, `raw()`, the `call!` macro), one file per interface group, `mock.rs` (fake runtime).

## Rules

- **Never edit generated files.** Change `xtask/src/main.rs` and regenerate. CI fails if the generated files differ from a fresh `cargo xtask gen`.
- **Use Valve's names in sys.** `EVROverlayError::VROverlayError_None`, `IVRSystem_FnTable::GetTrackedDeviceClass`: they match the SDK headers and Valve's wiki, so documentation is searchable.
- **Enums are newtypes, not Rust enums.** The runtime may return values newer than the SDK; a Rust enum would be UB.
- **Interface versions matter.** `sys::IVROverlay` is the latest (`IVROverlay_028`). Older ones live in `sys::legacy::v1_14_15` *with their own types*: enum values differ between versions (`VROverlayFlags` were indices in 1.x, bit masks now). Never pass a latest-SDK enum to a legacy table without converting.
- **Every safe method returns `Result`.** Missing table entries become `Error::Unsupported` (only happens with test backends).
- **Strings from OpenVR**: use `context::read_string`; it retries with the size OpenVR asks for. Treat `*_BufferTooSmall` as "retry", not failure.
- **Packed structs**: `VREvent_t`, `VRControllerState001_t`, `Compositor_FrameTiming`, `RenderModel_TextureMap_t`, `RenderModel_t` are 4-byte packed on Linux. Read their fields by value, never take references into them.

## Adding a safe wrapper

1. Find the method in `crates/rsvr-openvr-sys/src/generated.rs` (each table entry has the C++ signature and Valve's doc comment).
2. Add a method to the interface's wrapper using its call macro, e.g. `ovr!(self.SetOverlayAlpha(h.0, a))`.
3. Implement it in `mock.rs` (add `Name: Some(fn)` to the table, store state in `MockState`) and test it in `tests/mock_world.rs`.
4. `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace`.

## Testing

- `cargo test --workspace` runs everything without SteamVR: struct layouts, generator invariants, and the safe layer end to end on the mock.
- `cargo run -p rsvr-openvr --example devices` is a read-only check against the real runtime; it never starts SteamVR.
- Don't start SteamVR or connect as a Scene/Overlay app from tests: a Background connection is the only safe one on a machine someone may be using in VR.
