# Changelog

## 0.1.0 (unreleased)

- `rsvr-openvr-sys`: complete bindings for OpenVR SDK 2.15.6 (24 interfaces, 396 methods), generated from Valve's `openvr_api.json`, with Valve's doc comments. Plus SDK 1.14.15 under `legacy::v1_14_15` for interface versions the latest dropped (`IVROverlay_024`, `IVRSystem_022`, `IVRInput_010`, `IVRApplications_007`).
- Struct layouts checked against MSVC; method order checked against Valve's C function tables.
- Runtime loading of `openvr_api` (next to the exe, library path, SteamVR's install via `openvrpaths.vrpath`).
- `rsvr-openvr`: generated safe wrappers for every method of every interface, latest and legacy (396 + 372 methods); `Context` with named accessors; typed events; overlay-relative placement via `IVROverlay_024`; matrix helpers.
- `docs/api/`: generated Markdown reference (Rust and C++ signatures, Valve's comments, enums, structs) for grep and agents.
- `mock` feature: in-process fake SteamVR for tests.
