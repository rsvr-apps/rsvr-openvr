# System (`IVRSystem_026`)

Rust: `rsvr_openvr::System`, from `ctx.system()`. Raw table: `sys::IVRSystem_FnTable`.

## `GetRecommendedRenderTargetSize`

```rust
fn get_recommended_render_target_size(&self) -> Result<(u32, u32)>
```

C++: `void GetRecommendedRenderTargetSize(uint32_t * pnWidth, uint32_t * pnHeight)`

Valve:

```text
Suggested size for the intermediate render target that the distortion pulls from.
```

## `GetProjectionMatrix`

```rust
fn get_projection_matrix(&self, eye: EVREye, near_z: f32, far_z: f32) -> Result<HmdMatrix44_t>
```

C++: `struct vr::HmdMatrix44_t GetProjectionMatrix(vr::EVREye eEye, float fNearZ, float fFarZ)`

Valve:

```text
The projection matrix for the specified eye
```

## `GetProjectionRaw`

```rust
fn get_projection_raw(&self, eye: EVREye) -> Result<(f32, f32, f32, f32)>
```

C++: `void GetProjectionRaw(vr::EVREye eEye, float * pfLeft, float * pfRight, float * pfTop, float * pfBottom)`

Valve:

```text
The components necessary to build your own projection matrix in case your
application is doing something fancy like infinite Z
```

## `ComputeDistortion`

```rust
fn compute_distortion(&self, eye: EVREye, u: f32, v: f32) -> Result<Option<DistortionCoordinates_t>>
```

C++: `bool ComputeDistortion(vr::EVREye eEye, float fU, float fV, struct vr::DistortionCoordinates_t * pDistortionCoordinates)`

Returns `None` when the call returns `false`.

Valve:

```text
Gets the result of the distortion function for the specified eye and input UVs. UVs go from 0,0 in
the upper left of that eye's viewport and 1,1 in the lower right of that eye's viewport.
Returns true for success. Otherwise, returns false, and distortion coordinates are not suitable.
```

## `ComputeDistortionSet`

```rust
fn compute_distortion_set(&self, eye: EVREye, channel: EVRDistortionChannel, as_normalized_device_coordinates: bool, num_coordinates: u32, input: &DistortionCoordinate_t) -> Result<Option<DistortionCoordinate_t>>
```

C++: `bool ComputeDistortionSet(vr::EVREye eEye, vr::EVRDistortionChannel eChannel, bool bAsNormalizedDeviceCoordinates, uint32_t nNumCoordinates, const struct vr::DistortionCoordinate_t * pInput, struct vr::DistortionCoordinate_t * pOutput)`

Returns `None` when the call returns `false`.

Valve:

```text
Gets the result of the distortion functions for the specified eye and set of input UVs.
nNumCoordinates must be the number of elements of pInput and pOutput.
Returns true for success. Otherwise, returns false, and distortion coordinates are not suitable.
```

## `GetEyeToHeadTransform`

```rust
fn get_eye_to_head_transform(&self, eye: EVREye) -> Result<HmdMatrix34_t>
```

C++: `struct vr::HmdMatrix34_t GetEyeToHeadTransform(vr::EVREye eEye)`

Valve:

```text
Returns the transform from eye space to the head space. Eye space is the per-eye flavor of head
space that provides stereo disparity. Instead of Model * View * Projection the sequence is Model * View * Eye^-1 * Projection.
Normally View and Eye^-1 will be multiplied together and treated as View in your application.
```

## `GetTimeSinceLastVsync`

```rust
fn get_time_since_last_vsync(&self) -> Result<Option<(f32, u64)>>
```

C++: `bool GetTimeSinceLastVsync(float * pfSecondsSinceLastVsync, uint64_t * pulFrameCounter)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns the number of elapsed seconds since the last recorded vsync event. This
will come from a vsync timer event in the timer if possible or from the application-reported
time if that is not available. If no vsync times are available the function will
return zero for vsync time and frame counter and return false from the method.
```

## `GetD3D9AdapterIndex`

```rust
fn get_d3_d9_adapter_index(&self) -> Result<i32>
```

C++: `int32_t GetD3D9AdapterIndex()`

Valve:

```text
[D3D9 Only]
Returns the adapter index that the user should pass into CreateDevice to set up D3D9 in such
a way that it can go full screen exclusive on the HMD. Returns -1 if there was an error.
```

## `GetDXGIOutputInfo`

```rust
fn get_dxgi_output_info(&self) -> Result<i32>
```

C++: `void GetDXGIOutputInfo(int32_t * pnAdapterIndex)`

Valve:

```text
[D3D10/11 Only]
Returns the adapter index that the user should pass into EnumAdapters to create the device
and swap chain in DX10 and DX11. If an error occurs the index will be set to -1.
```

## `GetOutputDevice`

```rust
unsafe fn get_output_device(&self, texture_type: ETextureType, instance: *mut VkInstance_T) -> Result<u64>
```

C++: `void GetOutputDevice(uint64_t * pnDevice, vr::ETextureType textureType, struct VkInstance_T * pInstance)`

Valve:

```text
Returns platform- and texture-type specific adapter identification so that applications and the
compositor are creating textures and swap chains on the same GPU. If an error occurs the device
will be set to 0.
pInstance is an optional parameter that is required only when textureType is TextureType_Vulkan.
[D3D10/11/12 Only (D3D9 Not Supported)]
Returns the adapter LUID that identifies the GPU attached to the HMD. The user should
enumerate all adapters using IDXGIFactory::EnumAdapters and IDXGIAdapter::GetDesc to find
the adapter with the matching LUID, or use IDXGIFactory4::EnumAdapterByLuid.
The discovered IDXGIAdapter should be used to create the device and swap chain.
[Vulkan Only]
Returns the VkPhysicalDevice that should be used by the application.
pInstance must be the instance the application will use to query for the VkPhysicalDevice.  The application
must create the VkInstance with extensions returned by IVRCompositor::GetVulkanInstanceExtensionsRequired enabled.
[macOS Only]
For TextureType_IOSurface returns the id<MTLDevice> that should be used by the application.
On 10.13+ for TextureType_OpenGL returns the 'registryId' of the renderer which should be used
by the application. See Apple Technical Q&A QA1168 for information on enumerating GL Renderers, and the
new kCGLRPRegistryIDLow and kCGLRPRegistryIDHigh CGLRendererProperty values in the 10.13 SDK.
Pre 10.13 for TextureType_OpenGL returns 0, as there is no dependable way to correlate the HMDs MTLDevice
with a GL Renderer.
```

## `IsDisplayOnDesktop`

```rust
fn is_display_on_desktop(&self) -> Result<bool>
```

C++: `bool IsDisplayOnDesktop()`

Valve:

```text
Use to determine if the headset display is part of the desktop (i.e. extended) or hidden (i.e. direct mode).
```

## `SetDisplayVisibility`

```rust
fn set_display_visibility(&self, is_visible_on_desktop: bool) -> Result<bool>
```

C++: `bool SetDisplayVisibility(bool bIsVisibleOnDesktop)`

Valve:

```text
Set the display visibility (true = extended, false = direct mode).  Return value of true indicates that the change was successful.
```

## `GetDeviceToAbsoluteTrackingPose`

```rust
fn get_device_to_absolute_tracking_pose(&self, origin: ETrackingUniverseOrigin, predicted_seconds_to_photons_from_now: f32, tracked_device_pose_array: &mut [TrackedDevicePose_t]) -> Result<()>
```

C++: `void GetDeviceToAbsoluteTrackingPose(vr::ETrackingUniverseOrigin eOrigin, float fPredictedSecondsToPhotonsFromNow, struct vr::TrackedDevicePose_t * pTrackedDevicePoseArray, uint32_t unTrackedDevicePoseArrayCount)`

Valve:

```text
The pose that the tracker thinks that the HMD will be in at the specified number of seconds into the
future. Pass 0 to get the state at the instant the method is called. Most of the time the application should
calculate the time until the photons will be emitted from the display and pass that time into the method.
This is roughly analogous to the inverse of the view matrix in most applications, though
many games will need to do some additional rotation or translation on top of the rotation
and translation provided by the head pose.
For devices where bPoseIsValid is true the application can use the pose to position the device
in question. The provided array can be any size up to k_unMaxTrackedDeviceCount.
Seated experiences should call this method with TrackingUniverseSeated and receive poses relative
to the seated zero pose. Standing experiences should call this method with TrackingUniverseStanding
and receive poses relative to the Chaperone Play Area. TrackingUniverseRawAndUncalibrated should
probably not be used unless the application is the Chaperone calibration tool itself, but will provide
poses relative to the hardware-specific coordinate system in the driver.
```

## `GetSeatedZeroPoseToStandingAbsoluteTrackingPose`

```rust
fn get_seated_zero_pose_to_standing_absolute_tracking_pose(&self) -> Result<HmdMatrix34_t>
```

C++: `struct vr::HmdMatrix34_t GetSeatedZeroPoseToStandingAbsoluteTrackingPose()`

Valve:

```text
Returns the transform from the seated zero pose to the standing absolute tracking system. This allows
applications to represent the seated origin to used or transform object positions from one coordinate
system to the other.
The seated origin may or may not be inside the Play Area or Collision Bounds returned by IVRChaperone. Its position
depends on what the user has set from the Dashboard settings and previous calls to ResetSeatedZeroPose.
```

## `GetRawZeroPoseToStandingAbsoluteTrackingPose`

```rust
fn get_raw_zero_pose_to_standing_absolute_tracking_pose(&self) -> Result<HmdMatrix34_t>
```

C++: `struct vr::HmdMatrix34_t GetRawZeroPoseToStandingAbsoluteTrackingPose()`

Valve:

```text
Returns the transform from the tracking origin to the standing absolute tracking system. This allows
applications to convert from raw tracking space to the calibrated standing coordinate system.
```

## `GetSortedTrackedDeviceIndicesOfClass`

```rust
fn get_sorted_tracked_device_indices_of_class(&self, tracked_device_class: ETrackedDeviceClass, tracked_device_index_array: &mut [TrackedDeviceIndex_t], relative_to_tracked_device_index: TrackedDeviceIndex_t) -> Result<u32>
```

C++: `uint32_t GetSortedTrackedDeviceIndicesOfClass(vr::ETrackedDeviceClass eTrackedDeviceClass, vr::TrackedDeviceIndex_t * punTrackedDeviceIndexArray, uint32_t unTrackedDeviceIndexArrayCount, vr::TrackedDeviceIndex_t unRelativeToTrackedDeviceIndex)`

Valve:

```text
Get a sorted array of device indices of a given class of tracked devices (e.g. controllers).  Devices are sorted right to left
relative to the specified tracked device (default: hmd -- pass in -1 for absolute tracking space).  Returns the number of devices
in the list, or the size of the array needed if not large enough.
```

## `GetTrackedDeviceActivityLevel`

```rust
fn get_tracked_device_activity_level(&self, device_id: TrackedDeviceIndex_t) -> Result<EDeviceActivityLevel>
```

C++: `vr::EDeviceActivityLevel GetTrackedDeviceActivityLevel(vr::TrackedDeviceIndex_t unDeviceId)`

Valve:

```text
Returns the level of activity on the device.
```

## `ApplyTransform`

```rust
fn apply_transform(&self, tracked_device_pose: &TrackedDevicePose_t, transform: &HmdMatrix34_t) -> Result<TrackedDevicePose_t>
```

C++: `void ApplyTransform(struct vr::TrackedDevicePose_t * pOutputPose, const struct vr::TrackedDevicePose_t * pTrackedDevicePose, const struct vr::HmdMatrix34_t * pTransform)`

Valve:

```text
Convenience utility to apply the specified transform to the specified pose.
This properly transforms all pose components, including velocity and angular velocity
```

## `GetTrackedDeviceIndexForControllerRole`

```rust
fn get_tracked_device_index_for_controller_role(&self, device_type: ETrackedControllerRole) -> Result<TrackedDeviceIndex_t>
```

C++: `vr::TrackedDeviceIndex_t GetTrackedDeviceIndexForControllerRole(vr::ETrackedControllerRole unDeviceType)`

Valve:

```text
Returns the device index associated with a specific role, for example the left hand or the right hand. This function is deprecated in favor of the new IVRInput system.
```

## `GetControllerRoleForTrackedDeviceIndex`

```rust
fn get_controller_role_for_tracked_device_index(&self, device_index: TrackedDeviceIndex_t) -> Result<ETrackedControllerRole>
```

C++: `vr::ETrackedControllerRole GetControllerRoleForTrackedDeviceIndex(vr::TrackedDeviceIndex_t unDeviceIndex)`

Valve:

```text
Returns the controller type associated with a device index. This function is deprecated in favor of the new IVRInput system.
```

## `GetTrackedDeviceClass`

```rust
fn get_tracked_device_class(&self, device_index: TrackedDeviceIndex_t) -> Result<ETrackedDeviceClass>
```

C++: `vr::ETrackedDeviceClass GetTrackedDeviceClass(vr::TrackedDeviceIndex_t unDeviceIndex)`

Valve:

```text
Returns the device class of a tracked device. If there has not been a device connected in this slot
since the application started this function will return TrackedDevice_Invalid. For previous detected
devices the function will return the previously observed device class.
To determine which devices exist on the system, just loop from 0 to k_unMaxTrackedDeviceCount and check
the device class. Every device with something other than TrackedDevice_Invalid is associated with an
actual tracked device.
```

## `IsTrackedDeviceConnected`

```rust
fn is_tracked_device_connected(&self, device_index: TrackedDeviceIndex_t) -> Result<bool>
```

C++: `bool IsTrackedDeviceConnected(vr::TrackedDeviceIndex_t unDeviceIndex)`

Valve:

```text
Returns true if there is a device connected in this slot.
```

## `GetBoolTrackedDeviceProperty`

```rust
fn get_bool_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<bool>
```

C++: `bool GetBoolTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns a bool property. If the device index is not valid or the property is not a bool type this function will return false.
```

## `GetFloatTrackedDeviceProperty`

```rust
fn get_float_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<f32>
```

C++: `float GetFloatTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns a float property. If the device index is not valid or the property is not a float type this function will return 0.
```

## `GetInt32TrackedDeviceProperty`

```rust
fn get_int32_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<i32>
```

C++: `int32_t GetInt32TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns an int property. If the device index is not valid or the property is not a int type this function will return 0.
```

## `GetUint64TrackedDeviceProperty`

```rust
fn get_uint64_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<u64>
```

C++: `uint64_t GetUint64TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns a uint64 property. If the device index is not valid or the property is not a uint64 type this function will return 0.
```

## `GetMatrix34TrackedDeviceProperty`

```rust
fn get_matrix34_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<HmdMatrix34_t>
```

C++: `struct vr::HmdMatrix34_t GetMatrix34TrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns a matrix property. If the device index is not valid or the property is not a matrix type, this function will return identity.
```

## `GetArrayTrackedDeviceProperty`

```rust
unsafe fn get_array_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty, prop_type: PropertyTypeTag_t, buffer: *mut c_void, buffer_size: u32) -> Result<u32>
```

C++: `uint32_t GetArrayTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, vr::PropertyTypeTag_t propType, void * pBuffer, uint32_t unBufferSize, vr::ETrackedPropertyError * pError)`

Valve:

```text
Returns an array of one type of property. If the device index is not valid or the property is not a single value or an array of the specified type,
this function will return 0. Otherwise it returns the number of bytes necessary to hold the array of properties. If unBufferSize is
greater than the returned size and pBuffer is non-NULL, pBuffer is filled with the contents of array of properties.
```

## `GetStringTrackedDeviceProperty`

```rust
fn get_string_tracked_device_property(&self, device_index: TrackedDeviceIndex_t, prop: ETrackedDeviceProperty) -> Result<String>
```

C++: `uint32_t GetStringTrackedDeviceProperty(vr::TrackedDeviceIndex_t unDeviceIndex, vr::ETrackedDeviceProperty prop, char * pchValue, uint32_t unBufferSize, vr::ETrackedPropertyError * pError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Returns a string property. If the device index is not valid or the property is not a string type this function will
return 0. Otherwise it returns the length of the number of bytes necessary to hold this string including the trailing
null. Strings will always fit in buffers of k_unMaxPropertyStringSize characters.
```

## `GetPropErrorNameFromEnum`

```rust
fn get_prop_error_name_from_enum(&self, error: ETrackedPropertyError) -> Result<String>
```

C++: `const char * GetPropErrorNameFromEnum(vr::ETrackedPropertyError error)`

Valve:

```text
returns a string that corresponds with the specified property error. The string will be the name
of the error enum value for all valid error codes
```

## `PollNextEvent`

```rust
fn poll_next_event(&self) -> Result<Option<Event>>
```

C++: `bool PollNextEvent(struct vr::VREvent_t * pEvent, uint32_t uncbVREvent)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true and fills the event with the next event on the queue if there is one. If there are no events
this method returns false. uncbVREvent should be the size in bytes of the VREvent_t struct
```

## `PollNextEventWithPose`

```rust
fn poll_next_event_with_pose(&self, origin: ETrackingUniverseOrigin) -> Result<Option<(Event, TrackedDevicePose_t)>>
```

C++: `bool PollNextEventWithPose(vr::ETrackingUniverseOrigin eOrigin, struct vr::VREvent_t * pEvent, uint32_t uncbVREvent, vr::TrackedDevicePose_t * pTrackedDevicePose)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true and fills the event with the next event on the queue if there is one. If there are no events
this method returns false. Fills in the pose of the associated tracked device in the provided pose struct.
This pose will always be older than the call to this function and should not be used to render the device.
uncbVREvent should be the size in bytes of the VREvent_t struct
```

## `PollNextEventWithPoseAndOverlays`

```rust
fn poll_next_event_with_pose_and_overlays(&self, origin: ETrackingUniverseOrigin) -> Result<Option<(Event, TrackedDevicePose_t, VROverlayHandle_t)>>
```

C++: `bool PollNextEventWithPoseAndOverlays(vr::ETrackingUniverseOrigin eOrigin, struct vr::VREvent_t * pEvent, uint32_t uncbVREvent, struct vr::TrackedDevicePose_t * pTrackedDevicePose, vr::VROverlayHandle_t * pulOverlayHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true and fills the event with the next event on the queue, including any of this user's overlay event queues,
if there are any. If there are no events this method returns false. uncbVREvent should be the size in bytes of the VREvent_t struct.
If the event is targeted at a specific overlay, *pulOverlayHandle will be set to the handle, else k_ulOverlayHandleInvalid.
This method is equivalent to calling both PollNextEventWithPose, and IVROverlay::PollNextOverlayEvent for every overlay you create,
but is more efficient. You may pass NULL for pTrackedDevicePose if you don't care about poses. You must pass a valid pointer for
pulOverlayHandle, because otherwise the target for some events (like ButtonPress) would be ambiguous even with one overlay.
If you call this, you should not call PollNextEvent/WithPose(), since they all share the same read pointer.
```

## `GetEventTypeNameFromEnum`

```rust
fn get_event_type_name_from_enum(&self, r#type: EVREventType) -> Result<String>
```

C++: `const char * GetEventTypeNameFromEnum(vr::EVREventType eType)`

Valve:

```text
returns the name of an EVREvent enum value
```

## `GetHiddenAreaMesh`

```rust
fn get_hidden_area_mesh(&self, eye: EVREye, r#type: EHiddenAreaMeshType) -> Result<HiddenAreaMesh_t>
```

C++: `struct vr::HiddenAreaMesh_t GetHiddenAreaMesh(vr::EVREye eEye, vr::EHiddenAreaMeshType type)`

Valve:

```text
Returns the hidden area mesh for the current HMD. The pixels covered by this mesh will never be seen by the user after the lens distortion is
applied based on visibility to the panels. If this HMD does not have a hidden area mesh, the vertex data and count will be NULL and 0 respectively.
This mesh is meant to be rendered into the stencil buffer (or into the depth buffer setting nearz) before rendering each eye's view.
This will improve performance by letting the GPU early-reject pixels the user will never see before running the pixel shader.
NOTE: Render this mesh with backface culling disabled since the winding order of the vertices can be different per-HMD or per-eye.
Setting the bInverse argument to true will produce the visible area mesh that is commonly used in place of full-screen quads. The visible area mesh covers all of the pixels the hidden area mesh does not cover.
Setting the bLineLoop argument will return a line loop of vertices in HiddenAreaMesh_t->pVertexData with HiddenAreaMesh_t->unTriangleCount set to the number of vertices.
```

## `GetEyeTrackedFoveationCenter`

```rust
fn get_eye_tracked_foveation_center(&self) -> Result<Option<(HmdVector2_t, HmdVector2_t)>>
```

C++: `bool GetEyeTrackedFoveationCenter(struct vr::HmdVector2_t * pNdcLeft, struct vr::HmdVector2_t * pNdcRight)`

Returns `None` when the call returns `false`.

Valve:

```text
Provides per-eye NDC foveation centers based on eye tracking, using the projection matrices accessible
from IVRSystem::GetProjectionMatrix(...). Returns true if these NDC points are valid; false otherwise.
This API will return false on systems that do not have an eye tracker, or may transiently return false if a
system's eye tracker reports that eye tracking is invalid.
```

## `GetEyeTrackedFoveationCenterForProjection`

```rust
fn get_eye_tracked_foveation_center_for_projection(&self, proj_mat: &HmdMatrix44_t) -> Result<Option<HmdVector2_t>>
```

C++: `bool GetEyeTrackedFoveationCenterForProjection(const struct vr::HmdMatrix44_t * pProjMat, struct vr::HmdVector2_t * pNdc)`

Returns `None` when the call returns `false`.

Valve:

```text
A variant of GetEyeTrackedFoveationCenter(...), where the caller specifies the projection matrix to use.
Use this if you need a foveation center for a projection matrix other than what is returned from IVRSystem::GetProjectionMatrix(...).
```

## `GetControllerState`

```rust
fn get_controller_state(&self, controller_device_index: TrackedDeviceIndex_t) -> Result<Option<VRControllerState_t>>
```

C++: `bool GetControllerState(vr::TrackedDeviceIndex_t unControllerDeviceIndex, vr::VRControllerState_t * pControllerState, uint32_t unControllerStateSize)`

Returns `None` when the call returns `false`.

Valve:

```text
Fills the supplied struct with the current state of the controller. Returns false if the controller index
is invalid. This function is deprecated in favor of the new IVRInput system.
```

## `GetControllerStateWithPose`

```rust
fn get_controller_state_with_pose(&self, origin: ETrackingUniverseOrigin, controller_device_index: TrackedDeviceIndex_t) -> Result<Option<(VRControllerState_t, TrackedDevicePose_t)>>
```

C++: `bool GetControllerStateWithPose(vr::ETrackingUniverseOrigin eOrigin, vr::TrackedDeviceIndex_t unControllerDeviceIndex, vr::VRControllerState_t * pControllerState, uint32_t unControllerStateSize, struct vr::TrackedDevicePose_t * pTrackedDevicePose)`

Returns `None` when the call returns `false`.

Valve:

```text
fills the supplied struct with the current state of the controller and the provided pose with the pose of
the controller when the controller state was updated most recently. Use this form if you need a precise controller
pose as input to your application when the user presses or releases a button. This function is deprecated in favor of the new IVRInput system.
```

## `TriggerHapticPulse`

```rust
fn trigger_haptic_pulse(&self, controller_device_index: TrackedDeviceIndex_t, axis_id: u32, duration_micro_sec: u16) -> Result<()>
```

C++: `void TriggerHapticPulse(vr::TrackedDeviceIndex_t unControllerDeviceIndex, uint32_t unAxisId, unsigned short usDurationMicroSec)`

Valve:

```text
Trigger a single haptic pulse on a controller. After this call the application may not trigger another haptic pulse on this controller
and axis combination for 5ms. This function is deprecated in favor of the new IVRInput system.
```

## `GetButtonIdNameFromEnum`

```rust
fn get_button_id_name_from_enum(&self, button_id: EVRButtonId) -> Result<String>
```

C++: `const char * GetButtonIdNameFromEnum(vr::EVRButtonId eButtonId)`

Valve:

```text
returns the name of an EVRButtonId enum value. This function is deprecated in favor of the new IVRInput system.
```

## `GetControllerAxisTypeNameFromEnum`

```rust
fn get_controller_axis_type_name_from_enum(&self, axis_type: EVRControllerAxisType) -> Result<String>
```

C++: `const char * GetControllerAxisTypeNameFromEnum(vr::EVRControllerAxisType eAxisType)`

Valve:

```text
returns the name of an EVRControllerAxisType enum value. This function is deprecated in favor of the new IVRInput system.
```

## `IsInputAvailable`

```rust
fn is_input_available(&self) -> Result<bool>
```

C++: `bool IsInputAvailable()`

Valve:

```text
Returns true if this application is receiving input from the system. This would return false if
system-related functionality is consuming the input stream.
```

## `IsSteamVRDrawingControllers`

```rust
fn is_steam_vr_drawing_controllers(&self) -> Result<bool>
```

C++: `bool IsSteamVRDrawingControllers()`

Valve:

```text
Returns true SteamVR is drawing controllers on top of the application. Applications should consider
not drawing anything attached to the user's hands in this case.
```

## `ShouldApplicationPause`

```rust
fn should_application_pause(&self) -> Result<bool>
```

C++: `bool ShouldApplicationPause()`

Valve:

```text
Returns true if the user has put SteamVR into a mode that is distracting them from the application.
For applications where this is appropriate, the application should pause ongoing activity.
```

## `ShouldApplicationReduceRenderingWork`

```rust
fn should_application_reduce_rendering_work(&self) -> Result<bool>
```

C++: `bool ShouldApplicationReduceRenderingWork()`

Valve:

```text
Returns true if SteamVR is doing significant rendering work and the game should do what it can to reduce
its own workload. One common way to do this is to reduce the size of the render target provided for each eye.
```

## `PerformFirmwareUpdate`

```rust
fn perform_firmware_update(&self, device_index: TrackedDeviceIndex_t) -> Result<()>
```

C++: `vr::EVRFirmwareError PerformFirmwareUpdate(vr::TrackedDeviceIndex_t unDeviceIndex)`

Valve:

```text
Performs the actual firmware update if applicable.
The following events will be sent, if VRFirmwareError_None was returned: VREvent_FirmwareUpdateStarted, VREvent_FirmwareUpdateFinished
Use the properties Prop_Firmware_UpdateAvailable_Bool, Prop_Firmware_ManualUpdate_Bool, and Prop_Firmware_ManualUpdateURL_String
to figure our whether a firmware update is available, and to figure out whether its a manual update
Prop_Firmware_ManualUpdateURL_String should point to an URL describing the manual update process
```

## `AcknowledgeQuit_Exiting`

```rust
fn acknowledge_quit_exiting(&self) -> Result<()>
```

C++: `void AcknowledgeQuit_Exiting()`

Valve:

```text
Call this to acknowledge to the system that VREvent_Quit has been received and that the process is exiting.
This extends the timeout until the process is killed.
```

## `GetAppContainerFilePaths`

```rust
fn get_app_container_file_paths(&self) -> Result<String>
```

C++: `uint32_t GetAppContainerFilePaths(char * pchBuffer, uint32_t unBufferSize)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Retrieves a null-terminated, semicolon-delimited list of UTF8 file paths that an application
must have read access to when running inside of an app container. Returns the number of bytes
needed to hold the list.
```

## `GetRuntimeVersion`

```rust
fn get_runtime_version(&self) -> Result<String>
```

C++: `const char * GetRuntimeVersion()`

Valve:

```text
Returns the current version of the SteamVR runtime. The returned string will remain valid until VR_Shutdown is called.
NOTE: Is it not appropriate to use this version to test for the presence of any SteamVR feature. Only use this version
number for logging or showing to a user, and not to try to detect anything at runtime. When appropriate, feature-specific
presence information is provided by other APIs.
```

## `SetSDKVersion`

```rust
fn set_sdk_version(&self, version_major: u32, version_minor: u32, version_build: u32) -> Result<()>
```

C++: `vr::EVRInitError SetSDKVersion(uint32_t nVersionMajor, uint32_t nVersionMinor, uint32_t nVersionBuild)`

Valve:

```text
Tells the SteamVR runtime which version of the SDK our client was compiled against.
```

