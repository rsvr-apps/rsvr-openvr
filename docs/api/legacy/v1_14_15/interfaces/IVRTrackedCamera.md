# TrackedCamera (`IVRTrackedCamera_006`)

Rust: `rsvr_openvr::legacy::v1_14_15::TrackedCamera`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::TrackedCamera>()`. Raw table: `sys::legacy::v1_14_15::IVRTrackedCamera_FnTable`.

## `GetCameraErrorNameFromEnum`

```rust
fn get_camera_error_name_from_enum(&self, camera_error: EVRTrackedCameraError) -> Result<String>
```

C++: `const char * GetCameraErrorNameFromEnum(vr::EVRTrackedCameraError eCameraError)`

Valve:

```text
Returns a string for an error
```

## `HasCamera`

```rust
fn has_camera(&self, device_index: TrackedDeviceIndex_t) -> Result<bool>
```

C++: `vr::EVRTrackedCameraError HasCamera(vr::TrackedDeviceIndex_t nDeviceIndex, bool * pHasCamera)`

Valve:

```text
For convenience, same as tracked property request Prop_HasCamera_Bool
```

## `GetCameraFrameSize`

```rust
fn get_camera_frame_size(&self, device_index: TrackedDeviceIndex_t, frame_type: EVRTrackedCameraFrameType) -> Result<(u32, u32, u32)>
```

C++: `vr::EVRTrackedCameraError GetCameraFrameSize(vr::TrackedDeviceIndex_t nDeviceIndex, vr::EVRTrackedCameraFrameType eFrameType, uint32_t * pnWidth, uint32_t * pnHeight, uint32_t * pnFrameBufferSize)`

Valve:

```text
Gets size of the image frame.
```

## `GetCameraIntrinsics`

```rust
fn get_camera_intrinsics(&self, device_index: TrackedDeviceIndex_t, camera_index: u32, frame_type: EVRTrackedCameraFrameType) -> Result<(HmdVector2_t, HmdVector2_t)>
```

C++: `vr::EVRTrackedCameraError GetCameraIntrinsics(vr::TrackedDeviceIndex_t nDeviceIndex, uint32_t nCameraIndex, vr::EVRTrackedCameraFrameType eFrameType, vr::HmdVector2_t * pFocalLength, vr::HmdVector2_t * pCenter)`

## `GetCameraProjection`

```rust
fn get_camera_projection(&self, device_index: TrackedDeviceIndex_t, camera_index: u32, frame_type: EVRTrackedCameraFrameType, z_near: f32, z_far: f32) -> Result<HmdMatrix44_t>
```

C++: `vr::EVRTrackedCameraError GetCameraProjection(vr::TrackedDeviceIndex_t nDeviceIndex, uint32_t nCameraIndex, vr::EVRTrackedCameraFrameType eFrameType, float flZNear, float flZFar, vr::HmdMatrix44_t * pProjection)`

## `AcquireVideoStreamingService`

```rust
fn acquire_video_streaming_service(&self, device_index: TrackedDeviceIndex_t) -> Result<TrackedCameraHandle_t>
```

C++: `vr::EVRTrackedCameraError AcquireVideoStreamingService(vr::TrackedDeviceIndex_t nDeviceIndex, vr::TrackedCameraHandle_t * pHandle)`

Valve:

```text
Acquiring streaming service permits video streaming for the caller. Releasing hints the system that video services do not need to be maintained for this client.
If the camera has not already been activated, a one time spin up may incur some auto exposure as well as initial streaming frame delays.
The camera should be considered a global resource accessible for shared consumption but not exclusive to any caller.
The camera may go inactive due to lack of active consumers or headset idleness.
```

## `ReleaseVideoStreamingService`

```rust
fn release_video_streaming_service(&self, tracked_camera: TrackedCameraHandle_t) -> Result<()>
```

C++: `vr::EVRTrackedCameraError ReleaseVideoStreamingService(vr::TrackedCameraHandle_t hTrackedCamera)`

## `GetVideoStreamFrameBuffer`

```rust
unsafe fn get_video_stream_frame_buffer(&self, tracked_camera: TrackedCameraHandle_t, frame_type: EVRTrackedCameraFrameType, frame_buffer: *mut c_void, frame_buffer_size: u32) -> Result<CameraVideoStreamFrameHeader_t>
```

C++: `vr::EVRTrackedCameraError GetVideoStreamFrameBuffer(vr::TrackedCameraHandle_t hTrackedCamera, vr::EVRTrackedCameraFrameType eFrameType, void * pFrameBuffer, uint32_t nFrameBufferSize, vr::CameraVideoStreamFrameHeader_t * pFrameHeader, uint32_t nFrameHeaderSize)`

Valve:

```text
Copies the image frame into a caller's provided buffer. The image data is currently provided as RGBA data, 4 bytes per pixel.
A caller can provide null for the framebuffer or frameheader if not desired. Requesting the frame header first, followed by the frame buffer allows
the caller to determine if the frame as advanced per the frame header sequence.
If there is no frame available yet, due to initial camera spinup or re-activation, the error will be VRTrackedCameraError_NoFrameAvailable.
Ideally a caller should be polling at ~16ms intervals
```

## `GetVideoStreamTextureSize`

```rust
fn get_video_stream_texture_size(&self, device_index: TrackedDeviceIndex_t, frame_type: EVRTrackedCameraFrameType) -> Result<(VRTextureBounds_t, u32, u32)>
```

C++: `vr::EVRTrackedCameraError GetVideoStreamTextureSize(vr::TrackedDeviceIndex_t nDeviceIndex, vr::EVRTrackedCameraFrameType eFrameType, vr::VRTextureBounds_t * pTextureBounds, uint32_t * pnWidth, uint32_t * pnHeight)`

Valve:

```text
Gets size of the image frame.
```

## `GetVideoStreamTextureD3D11`

```rust
unsafe fn get_video_stream_texture_d3_d11(&self, tracked_camera: TrackedCameraHandle_t, frame_type: EVRTrackedCameraFrameType, d3_d11_device_or_resource: *mut c_void, d3_d11_shader_resource_view: *mut *mut c_void) -> Result<CameraVideoStreamFrameHeader_t>
```

C++: `vr::EVRTrackedCameraError GetVideoStreamTextureD3D11(vr::TrackedCameraHandle_t hTrackedCamera, vr::EVRTrackedCameraFrameType eFrameType, void * pD3D11DeviceOrResource, void ** ppD3D11ShaderResourceView, vr::CameraVideoStreamFrameHeader_t * pFrameHeader, uint32_t nFrameHeaderSize)`

Valve:

```text
Access a shared D3D11 texture for the specified tracked camera stream.
The camera frame type VRTrackedCameraFrameType_Undistorted is not supported directly as a shared texture. It is an interior subregion of the shared texture VRTrackedCameraFrameType_MaximumUndistorted.
Instead, use GetVideoStreamTextureSize() with VRTrackedCameraFrameType_Undistorted to determine the proper interior subregion bounds along with GetVideoStreamTextureD3D11() with
VRTrackedCameraFrameType_MaximumUndistorted to provide the texture. The VRTrackedCameraFrameType_MaximumUndistorted will yield an image where the invalid regions are decoded
by the alpha channel having a zero component. The valid regions all have a non-zero alpha component. The subregion as described by VRTrackedCameraFrameType_Undistorted
guarantees a rectangle where all pixels are valid.
```

## `GetVideoStreamTextureGL`

```rust
fn get_video_stream_texture_gl(&self, tracked_camera: TrackedCameraHandle_t, frame_type: EVRTrackedCameraFrameType) -> Result<(glUInt_t, CameraVideoStreamFrameHeader_t)>
```

C++: `vr::EVRTrackedCameraError GetVideoStreamTextureGL(vr::TrackedCameraHandle_t hTrackedCamera, vr::EVRTrackedCameraFrameType eFrameType, vr::glUInt_t * pglTextureId, vr::CameraVideoStreamFrameHeader_t * pFrameHeader, uint32_t nFrameHeaderSize)`

Valve:

```text
Access a shared GL texture for the specified tracked camera stream
```

## `ReleaseVideoStreamTextureGL`

```rust
fn release_video_stream_texture_gl(&self, tracked_camera: TrackedCameraHandle_t, gl_texture_id: glUInt_t) -> Result<()>
```

C++: `vr::EVRTrackedCameraError ReleaseVideoStreamTextureGL(vr::TrackedCameraHandle_t hTrackedCamera, vr::glUInt_t glTextureId)`

## `SetCameraTrackingSpace`

```rust
fn set_camera_tracking_space(&self, universe: ETrackingUniverseOrigin) -> Result<()>
```

C++: `void SetCameraTrackingSpace(vr::ETrackingUniverseOrigin eUniverse)`

## `GetCameraTrackingSpace`

```rust
fn get_camera_tracking_space(&self) -> Result<ETrackingUniverseOrigin>
```

C++: `vr::ETrackingUniverseOrigin GetCameraTrackingSpace()`

