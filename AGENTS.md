# Working on rsvr-openvr (for AI agents and humans)

## Map

- `sdk/`: Valve's OpenVR SDK files (do not edit). `sdk/legacy/<tag>/`: older SDKs kept for interface versions the latest dropped.
- **`docs/api/`: start here to find a method.** One file per interface (`interfaces/IVROverlay.md`), each method with its Rust signature, C++ signature and Valve's comment; `enums.md`, `structs.md`; legacy SDKs under `legacy/`. `grep -rn "fn .*overlay_key" docs/api` beats reading source.
- `xtask/`: the generator. `src/main.rs` parses the SDK and writes the sys bindings; `src/safe.rs` writes the safe layer and `docs/api`. `cargo xtask layout` writes `crates/rsvr-openvr-sys/tests/layout_*.rs` (Windows + Visual Studio).
- `crates/rsvr-openvr-sys/`: generated bindings + `runtime.rs` (loads `openvr_api`, entry points).
- `crates/rsvr-openvr/`: safe layer. `src/api/` is generated (one wrapper struct per interface, e.g. `Overlay`, reached by `ctx.overlay()` or `ctx.get::<legacy::v1_14_15::Overlay>()`). Hand-written: `context.rs` (connection, `get()`, `raw()`), `error.rs`, `event.rs` (typed `VREvent_t`), `ext.rs` (conveniences on top of the generated layer), `math.rs`, `mock.rs` (fake runtime).

## Rules

- **Never edit generated files** (`generated.rs`, `legacy/`, `src/api/`, `docs/api/`). Change the generator and regenerate. CI fails if they differ from a fresh `cargo xtask gen`.
- **Use Valve's names in sys.** `EVROverlayError::VROverlayError_None`, `IVRSystem_FnTable::GetTrackedDeviceClass`: they match the SDK headers and Valve's wiki, so documentation is searchable.
- **Enums are newtypes, not Rust enums.** The runtime may return values newer than the SDK; a Rust enum would be UB.
- **Interface versions matter.** `sys::IVROverlay` is the latest (`IVROverlay_028`). Older ones live in `sys::legacy::v1_14_15` *with their own types*: enum values differ between versions (`VROverlayFlags` were indices in 1.x, bit masks now). Never pass a latest-SDK enum to a legacy table without converting.
- **Every safe method returns `Result`.** Missing table entries become `Error::Unsupported` (only happens with test backends).
- **How C maps to Rust** (generated, `xtask/src/safe.rs`): `const char*` → `&str`; `const T*` → `&T`; `T*` out-params → return values; string buffers → `String` (retried at the size OpenVR asks for); `(T*, count)` → slice; count-query arrays → `Vec`; struct-size params → filled in; error enums → `Result`; `bool` with outputs → `Option`. Raw pointers (`void*`, textures, handles) make the method `unsafe`.
- **A wrapper looks wrong?** Fix the rule in `safe.rs` (or add the method to `SLICE_OVERRIDES` / `NULLABLE` when Valve's JSON lacks the annotation), never hand-patch `src/api/`.
- **Packed structs**: `VREvent_t`, `VRControllerState001_t`, `Compositor_FrameTiming`, `RenderModel_TextureMap_t`, `RenderModel_t` are 4-byte packed on Linux. Read their fields by value, never take references into them.

## Adding to the mock

Every method already has a safe wrapper. To make one work on the mock:

1. Implement it in `mock.rs` (add `Name: Some(fn)` to the interface's table, keep state in `MockState`).
2. Test it in `tests/mock_world.rs`.
3. `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace`.

## Testing

- `cargo test --workspace` runs everything without SteamVR: struct layouts, generator invariants, and the safe layer end to end on the mock.
- `cargo run -p rsvr-openvr --example devices` is a read-only check against the real runtime; it never starts SteamVR.
- Don't start SteamVR or connect as a Scene/Overlay app from tests: a Background connection is the only safe one on a machine someone may be using in VR.
