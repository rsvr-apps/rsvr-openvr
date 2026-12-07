# Chaperone (`IVRChaperone_004`)

Rust: `rsvr_openvr::Chaperone`, from `ctx.chaperone()`. Raw table: `sys::IVRChaperone_FnTable`.

## `GetCalibrationState`

```rust
fn get_calibration_state(&self) -> Result<ChaperoneCalibrationState>
```

C++: `vr::ChaperoneCalibrationState GetCalibrationState()`

Valve:

```text
Get the current state of Chaperone calibration. This state can change at any time during a session due to physical base station changes. *
```

## `GetPlayAreaSize`

```rust
fn get_play_area_size(&self) -> Result<Option<(f32, f32)>>
```

C++: `bool GetPlayAreaSize(float * pSizeX, float * pSizeZ)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the width and depth of the Play Area (formerly named Soft Bounds) in X and Z.
Tracking space center (0,0,0) is the center of the Play Area. *
```

## `GetPlayAreaRect`

```rust
fn get_play_area_rect(&self) -> Result<Option<HmdQuad_t>>
```

C++: `bool GetPlayAreaRect(struct vr::HmdQuad_t * rect)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns a quad describing the Play Area (formerly named Soft Bounds).
The corners form a rectangle.
Corners are in counter-clockwise order, starting at the front-right.
The positions are given relative to the standing origin.
The center of the rectangle is the center of the user's calibrated play space, not necessarily the standing
origin.
The Play Area's forward direction goes from its center through the mid-point of a line drawn between the
first and second corner.
The quad lies on the XZ plane (height = 0y), with 2 sides parallel to the X-axis and two sides parallel
to the Z-axis of the user's calibrated Play Area. *
```

## `ReloadInfo`

```rust
fn reload_info(&self) -> Result<()>
```

C++: `void ReloadInfo()`

Valve:

```text
Reload Chaperone data from the .vrchap file on disk.
```

## `SetSceneColor`

```rust
fn set_scene_color(&self, color: HmdColor_t) -> Result<()>
```

C++: `void SetSceneColor(struct vr::HmdColor_t color)`

Valve:

```text
Optionally give the chaperone system a hit about the color and brightness in the scene *
```

## `GetBoundsColor`

```rust
fn get_bounds_color(&self, output_color_array: &mut [HmdColor_t], collision_bounds_fade_distance: f32) -> Result<HmdColor_t>
```

C++: `void GetBoundsColor(struct vr::HmdColor_t * pOutputColorArray, int nNumOutputColors, float flCollisionBoundsFadeDistance, struct vr::HmdColor_t * pOutputCameraColor)`

Valve:

```text
Get the current chaperone bounds draw color and brightness *
```

## `AreBoundsVisible`

```rust
fn are_bounds_visible(&self) -> Result<bool>
```

C++: `bool AreBoundsVisible()`

Valve:

```text
Determine whether the bounds are showing right now *
```

## `ForceBoundsVisible`

```rust
fn force_bounds_visible(&self, force: bool) -> Result<()>
```

C++: `void ForceBoundsVisible(bool bForce)`

Valve:

```text
Force the bounds to show, mostly for utilities *
```

## `ResetZeroPose`

```rust
fn reset_zero_pose(&self, tracking_universe_origin: ETrackingUniverseOrigin) -> Result<()>
```

C++: `void ResetZeroPose(vr::ETrackingUniverseOrigin eTrackingUniverseOrigin)`

Valve:

```text
Sets the zero pose for the given tracker coordinate system to the current position and yaw of the HMD. After
ResetZeroPose all GetDeviceToAbsoluteTrackingPose calls as the origin will be relative to this new zero pose.
The new zero coordinate system will not change the fact that the Y axis is up in the real world, so the next
pose returned from GetDeviceToAbsoluteTrackingPose after a call to ResetZeroPose may not be exactly an
identity matrix.
NOTE: This function overrides the user's previously saved zero pose and should only be called as the result of a user action.
Users are also able to set their zero pose via the OpenVR Dashboard.
```

