# SpatialAnchors (`IVRSpatialAnchors_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::SpatialAnchors`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::SpatialAnchors>()`. Raw table: `sys::legacy::v1_14_15::IVRSpatialAnchors_FnTable`.

## `CreateSpatialAnchorFromDescriptor`

```rust
fn create_spatial_anchor_from_descriptor(&self, descriptor: &str) -> Result<SpatialAnchorHandle_t>
```

C++: `vr::EVRSpatialAnchorError CreateSpatialAnchorFromDescriptor(const char * pchDescriptor, vr::SpatialAnchorHandle_t * pHandleOut)`

Valve:

```text
Returns a handle for an spatial anchor described by "descriptor".  On success, pHandle
will contain a handle valid for this session.  Caller can wait for an event or occasionally
poll GetSpatialAnchorPose() to find the virtual coordinate associated with this anchor.
```

## `CreateSpatialAnchorFromPose`

```rust
fn create_spatial_anchor_from_pose(&self, device_index: TrackedDeviceIndex_t, origin: ETrackingUniverseOrigin) -> Result<(SpatialAnchorPose_t, SpatialAnchorHandle_t)>
```

C++: `vr::EVRSpatialAnchorError CreateSpatialAnchorFromPose(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackingUniverseOrigin eOrigin, struct vr::SpatialAnchorPose_t * pPose, vr::SpatialAnchorHandle_t * pHandleOut)`

Valve:

```text
Returns a handle for an new spatial anchor at pPose.  On success, pHandle
will contain a handle valid for this session.  Caller can wait for an event or occasionally
poll GetSpatialAnchorDescriptor() to find the permanent descriptor for this pose.
The result of GetSpatialAnchorPose() may evolve from this initial position if the driver chooses
to update it.
The anchor will be associated with the driver that provides unDeviceIndex, and the driver may use that specific
device as a hint for how to best create the anchor.
The eOrigin must match whatever tracking origin you are working in (seated/standing/raw).
This should be called when the user is close to (and ideally looking at/interacting with) the target physical
location.  At that moment, the driver will have the most information about how to recover that physical point
in the future, and the quality of the anchor (when the descriptor is re-used) will be highest.
The caller may decide to apply offsets from this initial pose, but is advised to stay relatively close to the
original pose location for highest fidelity.
```

## `GetSpatialAnchorPose`

```rust
fn get_spatial_anchor_pose(&self, handle: SpatialAnchorHandle_t, origin: ETrackingUniverseOrigin) -> Result<SpatialAnchorPose_t>
```

C++: `vr::EVRSpatialAnchorError GetSpatialAnchorPose(vr::SpatialAnchorHandle_t unHandle, vr::ETrackingUniverseOrigin eOrigin, struct vr::SpatialAnchorPose_t * pPoseOut)`

Valve:

```text
Get the pose for a given handle.  This is intended to be cheap enough to call every frame (or fairly often)
so that the driver can refine this position when it has more information available.
```

## `GetSpatialAnchorDescriptor`

```rust
fn get_spatial_anchor_descriptor(&self, handle: SpatialAnchorHandle_t) -> Result<String>
```

C++: `vr::EVRSpatialAnchorError GetSpatialAnchorDescriptor(vr::SpatialAnchorHandle_t unHandle, char * pchDescriptorOut, uint32_t * punDescriptorBufferLenInOut)`

Valve:

```text
Get the descriptor for a given handle.  This will be empty for handles where the driver has not
yet built a descriptor.  It will be the application-supplied descriptor for previously saved anchors
that the application is requesting poses for.  If the driver has called UpdateSpatialAnchorDescriptor()
already in this session, it will be the descriptor provided by the driver.
Returns true if the descriptor fits into the buffer, else false.  Buffer size should be at least
k_unMaxSpatialAnchorDescriptorSize.
```

