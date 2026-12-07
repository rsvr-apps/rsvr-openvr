# ChaperoneSetup (`IVRChaperoneSetup_006`)

Rust: `rsvr_openvr::legacy::v1_14_15::ChaperoneSetup`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::ChaperoneSetup>()`. Raw table: `sys::legacy::v1_14_15::IVRChaperoneSetup_FnTable`.

## `CommitWorkingCopy`

```rust
fn commit_working_copy(&self, config_file: EChaperoneConfigFile) -> Result<bool>
```

C++: `bool CommitWorkingCopy(vr::EChaperoneConfigFile configFile)`

Valve:

```text
Saves the current working copy to disk
```

## `RevertWorkingCopy`

```rust
fn revert_working_copy(&self) -> Result<()>
```

C++: `void RevertWorkingCopy()`

Valve:

```text
Reverts the working copy to match the live chaperone calibration.
To modify existing data this MUST be do WHILE getting a non-error ChaperoneCalibrationStatus.
Only after this should you do gets and sets on the existing data.
```

## `GetWorkingPlayAreaSize`

```rust
fn get_working_play_area_size(&self) -> Result<Option<(f32, f32)>>
```

C++: `bool GetWorkingPlayAreaSize(float * pSizeX, float * pSizeZ)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the width and depth of the Play Area (formerly named Soft Bounds) in X and Z from the working copy.
Tracking space center (0,0,0) is the center of the Play Area.
```

## `GetWorkingPlayAreaRect`

```rust
fn get_working_play_area_rect(&self) -> Result<Option<HmdQuad_t>>
```

C++: `bool GetWorkingPlayAreaRect(struct vr::HmdQuad_t * rect)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the 4 corner positions of the Play Area (formerly named Soft Bounds) from the working copy.
Corners are in clockwise order.
Tracking space center (0,0,0) is the center of the Play Area.
It's a rectangle.
2 sides are parallel to the X axis and 2 sides are parallel to the Z axis.
Height of every corner is 0Y (on the floor). *
```

## `GetWorkingCollisionBoundsInfo`

```rust
fn get_working_collision_bounds_info(&self) -> Result<Option<Vec<HmdQuad_t>>>
```

C++: `bool GetWorkingCollisionBoundsInfo(struct vr::HmdQuad_t * pQuadsBuffer, uint32_t * punQuadsCount)`

Returns `None` when the call returns `false`.

Array output: queried for its count first, then filled.

Valve:

```text
Returns the number of Quads if the buffer points to null. Otherwise it returns Quads
into the buffer up to the max specified from the working copy.
```

## `GetLiveCollisionBoundsInfo`

```rust
fn get_live_collision_bounds_info(&self) -> Result<Option<Vec<HmdQuad_t>>>
```

C++: `bool GetLiveCollisionBoundsInfo(struct vr::HmdQuad_t * pQuadsBuffer, uint32_t * punQuadsCount)`

Returns `None` when the call returns `false`.

Array output: queried for its count first, then filled.

Valve:

```text
Returns the number of Quads if the buffer points to null. Otherwise it returns Quads
into the buffer up to the max specified.
```

## `GetWorkingSeatedZeroPoseToRawTrackingPose`

```rust
fn get_working_seated_zero_pose_to_raw_tracking_pose(&self) -> Result<Option<HmdMatrix34_t>>
```

C++: `bool GetWorkingSeatedZeroPoseToRawTrackingPose(struct vr::HmdMatrix34_t * pmatSeatedZeroPoseToRawTrackingPose)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the preferred seated position from the working copy.
```

## `GetWorkingStandingZeroPoseToRawTrackingPose`

```rust
fn get_working_standing_zero_pose_to_raw_tracking_pose(&self) -> Result<Option<HmdMatrix34_t>>
```

C++: `bool GetWorkingStandingZeroPoseToRawTrackingPose(struct vr::HmdMatrix34_t * pmatStandingZeroPoseToRawTrackingPose)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the standing origin from the working copy.
```

## `SetWorkingPlayAreaSize`

```rust
fn set_working_play_area_size(&self, size_x: f32, size_z: f32) -> Result<()>
```

C++: `void SetWorkingPlayAreaSize(float sizeX, float sizeZ)`

Valve:

```text
Sets the Play Area in the working copy.
```

## `SetWorkingCollisionBoundsInfo`

```rust
fn set_working_collision_bounds_info(&self, quads_buffer: &[HmdQuad_t]) -> Result<()>
```

C++: `void SetWorkingCollisionBoundsInfo(struct vr::HmdQuad_t * pQuadsBuffer, uint32_t unQuadsCount)`

Valve:

```text
Sets the Collision Bounds in the working copy. Note: ceiling height is ignored.
```

## `SetWorkingPerimeter`

```rust
fn set_working_perimeter(&self, point_buffer: &[HmdVector2_t]) -> Result<()>
```

C++: `void SetWorkingPerimeter(struct vr::HmdVector2_t * pPointBuffer, uint32_t unPointCount)`

Valve:

```text
Sets the Collision Bounds in the working copy.
```

## `SetWorkingSeatedZeroPoseToRawTrackingPose`

```rust
fn set_working_seated_zero_pose_to_raw_tracking_pose(&self, mat_seated_zero_pose_to_raw_tracking_pose: &HmdMatrix34_t) -> Result<()>
```

C++: `void SetWorkingSeatedZeroPoseToRawTrackingPose(const struct vr::HmdMatrix34_t * pMatSeatedZeroPoseToRawTrackingPose)`

Valve:

```text
Sets the preferred seated position in the working copy.
```

## `SetWorkingStandingZeroPoseToRawTrackingPose`

```rust
fn set_working_standing_zero_pose_to_raw_tracking_pose(&self, mat_standing_zero_pose_to_raw_tracking_pose: &HmdMatrix34_t) -> Result<()>
```

C++: `void SetWorkingStandingZeroPoseToRawTrackingPose(const struct vr::HmdMatrix34_t * pMatStandingZeroPoseToRawTrackingPose)`

Valve:

```text
Sets the preferred standing position in the working copy.
```

## `ReloadFromDisk`

```rust
fn reload_from_disk(&self, config_file: EChaperoneConfigFile) -> Result<()>
```

C++: `void ReloadFromDisk(vr::EChaperoneConfigFile configFile)`

Valve:

```text
Tear everything down and reload it from the file on disk
```

## `GetLiveSeatedZeroPoseToRawTrackingPose`

```rust
fn get_live_seated_zero_pose_to_raw_tracking_pose(&self) -> Result<Option<HmdMatrix34_t>>
```

C++: `bool GetLiveSeatedZeroPoseToRawTrackingPose(struct vr::HmdMatrix34_t * pmatSeatedZeroPoseToRawTrackingPose)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the preferred seated position.
```

## `ExportLiveToBuffer`

```rust
fn export_live_to_buffer(&self) -> Result<Option<String>>
```

C++: `bool ExportLiveToBuffer(char * pBuffer, uint32_t * pnBufferLength)`

Returns `None` when the call returns `false`.

## `ImportFromBufferToWorking`

```rust
fn import_from_buffer_to_working(&self, buffer: &str, import_flags: u32) -> Result<bool>
```

C++: `bool ImportFromBufferToWorking(const char * pBuffer, uint32_t nImportFlags)`

## `ShowWorkingSetPreview`

```rust
fn show_working_set_preview(&self) -> Result<()>
```

C++: `void ShowWorkingSetPreview()`

Valve:

```text
Shows the chaperone data in the working set to preview in the compositor.
```

## `HideWorkingSetPreview`

```rust
fn hide_working_set_preview(&self) -> Result<()>
```

C++: `void HideWorkingSetPreview()`

Valve:

```text
Hides the chaperone data in the working set to preview in the compositor (if it was visible).
```

## `RoomSetupStarting`

```rust
fn room_setup_starting(&self) -> Result<()>
```

C++: `void RoomSetupStarting()`

Valve:

```text
Fire an event that the tracking system can use to know room setup is about to begin. This lets the tracking
system make any last minute adjustments that should be incorporated into the new setup.  If the user is adjusting
live in HMD using a tweak tool, keep in mind that calling this might cause the user to see the room jump.
```

