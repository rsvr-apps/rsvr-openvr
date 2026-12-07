# HeadsetView (`IVRHeadsetView_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::HeadsetView`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::HeadsetView>()`. Raw table: `sys::legacy::v1_14_15::IVRHeadsetView_FnTable`.

## `SetHeadsetViewSize`

```rust
fn set_headset_view_size(&self, width: u32, height: u32) -> Result<()>
```

C++: `void SetHeadsetViewSize(uint32_t nWidth, uint32_t nHeight)`

Valve:

```text
Sets the resolution in pixels to render the headset view. These values are clamped to k_unHeadsetViewMaxWidth
and k_unHeadsetViewMaxHeight respectively. For cropped views, the rendered output will be fit to aspect ratio
defined by the the specified dimensions. For uncropped views, the caller should use GetHeadsetViewAspectRation
to adjust the requested render size to avoid squashing or stretching, and then apply letterboxing to compensate
when displaying the results.
```

## `GetHeadsetViewSize`

```rust
fn get_headset_view_size(&self) -> Result<(u32, u32)>
```

C++: `void GetHeadsetViewSize(uint32_t * pnWidth, uint32_t * pnHeight)`

Valve:

```text
Gets the current resolution used to render the headset view.
```

## `SetHeadsetViewMode`

```rust
fn set_headset_view_mode(&self, headset_view_mode: HeadsetViewMode_t) -> Result<()>
```

C++: `void SetHeadsetViewMode(vr::HeadsetViewMode_t eHeadsetViewMode)`

Valve:

```text
Set the mode used to render the headset view.
```

## `GetHeadsetViewMode`

```rust
fn get_headset_view_mode(&self) -> Result<HeadsetViewMode_t>
```

C++: `vr::HeadsetViewMode_t GetHeadsetViewMode()`

Valve:

```text
Get the current mode used to render the headset view.
```

## `SetHeadsetViewCropped`

```rust
fn set_headset_view_cropped(&self, cropped: bool) -> Result<()>
```

C++: `void SetHeadsetViewCropped(bool bCropped)`

Valve:

```text
Set whether or not the headset view should be rendered cropped to hide the hidden area mesh or not.
```

## `GetHeadsetViewCropped`

```rust
fn get_headset_view_cropped(&self) -> Result<bool>
```

C++: `bool GetHeadsetViewCropped()`

Valve:

```text
Get the current cropping status of the headset view.
```

## `GetHeadsetViewAspectRatio`

```rust
fn get_headset_view_aspect_ratio(&self) -> Result<f32>
```

C++: `float GetHeadsetViewAspectRatio()`

Valve:

```text
Get the aspect ratio (width:height) of the uncropped headset view (accounting for the current set mode).
```

## `SetHeadsetViewBlendRange`

```rust
fn set_headset_view_blend_range(&self, start_pct: f32, end_pct: f32) -> Result<()>
```

C++: `void SetHeadsetViewBlendRange(float flStartPct, float flEndPct)`

Valve:

```text
Set the range [0..1] that the headset view blends across the stereo overlapped area in cropped both mode.
```

## `GetHeadsetViewBlendRange`

```rust
fn get_headset_view_blend_range(&self) -> Result<(f32, f32)>
```

C++: `void GetHeadsetViewBlendRange(float * pStartPct, float * pEndPct)`

Valve:

```text
Get the current range [0..1] that the headset view blends across the stereo overlapped area in cropped both mode.
```

