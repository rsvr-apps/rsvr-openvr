# ExtendedDisplay (`IVRExtendedDisplay_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::ExtendedDisplay`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::ExtendedDisplay>()`. Raw table: `sys::legacy::v1_14_15::IVRExtendedDisplay_FnTable`.

## `GetWindowBounds`

```rust
fn get_window_bounds(&self) -> Result<(i32, i32, u32, u32)>
```

C++: `void GetWindowBounds(int32_t * pnX, int32_t * pnY, uint32_t * pnWidth, uint32_t * pnHeight)`

Valve:

```text
Size and position that the window needs to be on the VR display.
```

## `GetEyeOutputViewport`

```rust
fn get_eye_output_viewport(&self, eye: EVREye) -> Result<(u32, u32, u32, u32)>
```

C++: `void GetEyeOutputViewport(vr::EVREye eEye, uint32_t * pnX, uint32_t * pnY, uint32_t * pnWidth, uint32_t * pnHeight)`

Valve:

```text
Gets the viewport in the frame buffer to draw the output of the distortion into
```

## `GetDXGIOutputInfo`

```rust
fn get_dxgi_output_info(&self) -> Result<(i32, i32)>
```

C++: `void GetDXGIOutputInfo(int32_t * pnAdapterIndex, int32_t * pnAdapterOutputIndex)`

Valve:

```text
[D3D10/11 Only]
Returns the adapter index and output index that the user should pass into EnumAdapters and EnumOutputs
to create the device and swap chain in DX10 and DX11. If an error occurs both indices will be set to -1.
```

