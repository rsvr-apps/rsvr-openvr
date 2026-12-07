# Overlay (`IVROverlay_028`)

Rust: `rsvr_openvr::Overlay`, from `ctx.overlay()`. Raw table: `sys::IVROverlay_FnTable`.

## `FindOverlay`

```rust
fn find_overlay(&self, overlay_key: &str) -> Result<VROverlayHandle_t>
```

C++: `vr::EVROverlayError FindOverlay(const char * pchOverlayKey, vr::VROverlayHandle_t * pOverlayHandle)`

Valve:

```text
Finds an existing overlay with the specified key.
```

## `CreateOverlay`

```rust
fn create_overlay(&self, overlay_key: &str, overlay_name: &str) -> Result<VROverlayHandle_t>
```

C++: `vr::EVROverlayError CreateOverlay(const char * pchOverlayKey, const char * pchOverlayName, vr::VROverlayHandle_t * pOverlayHandle)`

Valve:

```text
Creates a new named overlay. All overlays start hidden and with default settings.
```

## `CreateSubviewOverlay`

```rust
fn create_subview_overlay(&self, parent_overlay_handle: VROverlayHandle_t, subview_overlay_key: &str, subview_overlay_name: &str) -> Result<VROverlayHandle_t>
```

C++: `vr::EVROverlayError CreateSubviewOverlay(vr::VROverlayHandle_t parentOverlayHandle, const char * pchSubviewOverlayKey, const char * pchSubviewOverlayName, vr::VROverlayHandle_t * pSubviewOverlayHandle)`

Valve:

```text
Creates a Subview Overlay, which is a separate image that gets composited onto an existing parent overlay based on a 2D transform.
Subview overlays may only be created for parent overlays of the same process.
```

## `DestroyOverlay`

```rust
fn destroy_overlay(&self, overlay_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError DestroyOverlay(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Destroys the specified overlay. When an application calls VR_Shutdown all overlays created by that app are
automatically destroyed.
```

## `GetOverlayKey`

```rust
fn get_overlay_key(&self, overlay_handle: VROverlayHandle_t) -> Result<String>
```

C++: `uint32_t GetOverlayKey(vr::VROverlayHandle_t ulOverlayHandle, char * pchValue, uint32_t unBufferSize, vr::EVROverlayError * pError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Fills the provided buffer with the string key of the overlay. Returns the size of buffer required to store the key, including
the terminating null character. k_unVROverlayMaxKeyLength will be enough bytes to fit the string.
```

## `GetOverlayName`

```rust
fn get_overlay_name(&self, overlay_handle: VROverlayHandle_t) -> Result<String>
```

C++: `uint32_t GetOverlayName(vr::VROverlayHandle_t ulOverlayHandle, char * pchValue, uint32_t unBufferSize, vr::EVROverlayError * pError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Fills the provided buffer with the friendly name of the overlay. Returns the size of buffer required to store the key, including
the terminating null character. k_unVROverlayMaxNameLength will be enough bytes to fit the string.
```

## `SetOverlayName`

```rust
fn set_overlay_name(&self, overlay_handle: VROverlayHandle_t, name: &str) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayName(vr::VROverlayHandle_t ulOverlayHandle, const char * pchName)`

Valve:

```text
set the name to use for this overlay
```

## `GetOverlayImageData`

```rust
unsafe fn get_overlay_image_data(&self, overlay_handle: VROverlayHandle_t, buffer: *mut c_void, buffer_size: u32) -> Result<(u32, u32)>
```

C++: `vr::EVROverlayError GetOverlayImageData(vr::VROverlayHandle_t ulOverlayHandle, void * pvBuffer, uint32_t unBufferSize, uint32_t * punWidth, uint32_t * punHeight)`

Valve:

```text
Gets the raw image data from an overlay. Overlay image data is always returned as RGBA data, 4 bytes per pixel. If the buffer is not large enough, width and height
will be set and VROverlayError_ArrayTooSmall is returned.
```

## `GetOverlayErrorNameFromEnum`

```rust
fn get_overlay_error_name_from_enum(&self, error: EVROverlayError) -> Result<String>
```

C++: `const char * GetOverlayErrorNameFromEnum(vr::EVROverlayError error)`

Valve:

```text
returns a string that corresponds with the specified overlay error. The string will be the name
of the error enum value for all valid error codes
```

## `SetOverlayRenderingPid`

```rust
fn set_overlay_rendering_pid(&self, overlay_handle: VROverlayHandle_t, pid: u32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayRenderingPid(vr::VROverlayHandle_t ulOverlayHandle, uint32_t unPID)`

Valve:

```text
Sets the pid that is allowed to render to this overlay (the creator pid is always allow to render),
by default this is the pid of the process that made the overlay
```

## `GetOverlayRenderingPid`

```rust
fn get_overlay_rendering_pid(&self, overlay_handle: VROverlayHandle_t) -> Result<u32>
```

C++: `uint32_t GetOverlayRenderingPid(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Gets the pid that is allowed to render to this overlay
```

## `SetOverlayFlag`

```rust
fn set_overlay_flag(&self, overlay_handle: VROverlayHandle_t, overlay_flag: VROverlayFlags, enabled: bool) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayFlag(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayFlags eOverlayFlag, bool bEnabled)`

Valve:

```text
Specify flag setting for a given overlay
```

## `GetOverlayFlag`

```rust
fn get_overlay_flag(&self, overlay_handle: VROverlayHandle_t, overlay_flag: VROverlayFlags) -> Result<bool>
```

C++: `vr::EVROverlayError GetOverlayFlag(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayFlags eOverlayFlag, bool * pbEnabled)`

Valve:

```text
Sets flag setting for a given overlay
```

## `GetOverlayFlags`

```rust
fn get_overlay_flags(&self, overlay_handle: VROverlayHandle_t) -> Result<u32>
```

C++: `vr::EVROverlayError GetOverlayFlags(vr::VROverlayHandle_t ulOverlayHandle, uint32_t * pFlags)`

Valve:

```text
Gets all the flags for a given overlay
```

## `SetOverlayColor`

```rust
fn set_overlay_color(&self, overlay_handle: VROverlayHandle_t, red: f32, green: f32, blue: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayColor(vr::VROverlayHandle_t ulOverlayHandle, float fRed, float fGreen, float fBlue)`

Valve:

```text
Sets the color tint of the overlay quad. Use 0.0 to 1.0 per channel.
```

## `GetOverlayColor`

```rust
fn get_overlay_color(&self, overlay_handle: VROverlayHandle_t) -> Result<(f32, f32, f32)>
```

C++: `vr::EVROverlayError GetOverlayColor(vr::VROverlayHandle_t ulOverlayHandle, float * pfRed, float * pfGreen, float * pfBlue)`

Valve:

```text
Gets the color tint of the overlay quad.
```

## `SetOverlayAlpha`

```rust
fn set_overlay_alpha(&self, overlay_handle: VROverlayHandle_t, alpha: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayAlpha(vr::VROverlayHandle_t ulOverlayHandle, float fAlpha)`

Valve:

```text
Sets the alpha of the overlay quad. Use 1.0 for 100 percent opacity to 0.0 for 0 percent opacity.
```

## `GetOverlayAlpha`

```rust
fn get_overlay_alpha(&self, overlay_handle: VROverlayHandle_t) -> Result<f32>
```

C++: `vr::EVROverlayError GetOverlayAlpha(vr::VROverlayHandle_t ulOverlayHandle, float * pfAlpha)`

Valve:

```text
Gets the alpha of the overlay quad. By default overlays are rendering at 100 percent alpha (1.0).
```

## `SetOverlayTexelAspect`

```rust
fn set_overlay_texel_aspect(&self, overlay_handle: VROverlayHandle_t, texel_aspect: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTexelAspect(vr::VROverlayHandle_t ulOverlayHandle, float fTexelAspect)`

Valve:

```text
Sets the aspect ratio of the texels in the overlay. 1.0 means the texels are square. 2.0 means the texels
are twice as wide as they are tall. Defaults to 1.0.
```

## `GetOverlayTexelAspect`

```rust
fn get_overlay_texel_aspect(&self, overlay_handle: VROverlayHandle_t) -> Result<f32>
```

C++: `vr::EVROverlayError GetOverlayTexelAspect(vr::VROverlayHandle_t ulOverlayHandle, float * pfTexelAspect)`

Valve:

```text
Gets the aspect ratio of the texels in the overlay. Defaults to 1.0
```

## `SetOverlaySortOrder`

```rust
fn set_overlay_sort_order(&self, overlay_handle: VROverlayHandle_t, sort_order: u32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlaySortOrder(vr::VROverlayHandle_t ulOverlayHandle, uint32_t unSortOrder)`

Valve:

```text
Sets the rendering sort order for the overlay. Overlays are rendered this order:
Overlays owned by the scene application
Overlays owned by some other application
Within a category overlays are rendered lowest sort order to highest sort order. Overlays with the same
sort order are rendered back to front base on distance from the HMD.
Subview overlays are always drawn immediately on top of their parent overlay, and the sort order is
only relative to their peer subviews for that overlay.
Sort order defaults to 0.
```

## `GetOverlaySortOrder`

```rust
fn get_overlay_sort_order(&self, overlay_handle: VROverlayHandle_t) -> Result<u32>
```

C++: `vr::EVROverlayError GetOverlaySortOrder(vr::VROverlayHandle_t ulOverlayHandle, uint32_t * punSortOrder)`

Valve:

```text
Gets the sort order of the overlay. See SetOverlaySortOrder for how this works.
```

## `SetOverlayWidthInMeters`

```rust
fn set_overlay_width_in_meters(&self, overlay_handle: VROverlayHandle_t, width_in_meters: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayWidthInMeters(vr::VROverlayHandle_t ulOverlayHandle, float fWidthInMeters)`

Valve:

```text
Sets the width of the overlay quad in meters. By default overlays are rendered on a quad that is 1 meter across
```

## `GetOverlayWidthInMeters`

```rust
fn get_overlay_width_in_meters(&self, overlay_handle: VROverlayHandle_t) -> Result<f32>
```

C++: `vr::EVROverlayError GetOverlayWidthInMeters(vr::VROverlayHandle_t ulOverlayHandle, float * pfWidthInMeters)`

Valve:

```text
Returns the width of the overlay quad in meters. By default overlays are rendered on a quad that is 1 meter across
```

## `SetOverlayCurvature`

```rust
fn set_overlay_curvature(&self, overlay_handle: VROverlayHandle_t, curvature: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayCurvature(vr::VROverlayHandle_t ulOverlayHandle, float fCurvature)`

Valve:

```text
Use to draw overlay as a curved surface. Curvature is a percentage from (0..1] where 1 is a fully closed cylinder.
For a specific radius, curvature can be computed as: overlay.width / (2 PI r).
```

## `GetOverlayCurvature`

```rust
fn get_overlay_curvature(&self, overlay_handle: VROverlayHandle_t) -> Result<f32>
```

C++: `vr::EVROverlayError GetOverlayCurvature(vr::VROverlayHandle_t ulOverlayHandle, float * pfCurvature)`

Valve:

```text
Returns the curvature of the overlay as a percentage from (0..1] where 1 is a fully closed cylinder.
```

## `SetOverlayPreCurvePitch`

```rust
fn set_overlay_pre_curve_pitch(&self, overlay_handle: VROverlayHandle_t, radians: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayPreCurvePitch(vr::VROverlayHandle_t ulOverlayHandle, float fRadians)`

Valve:

```text
Sets the pitch angle (in radians) of the overlay before curvature is applied -- to form a fan or disk.
```

## `GetOverlayPreCurvePitch`

```rust
fn get_overlay_pre_curve_pitch(&self, overlay_handle: VROverlayHandle_t) -> Result<f32>
```

C++: `vr::EVROverlayError GetOverlayPreCurvePitch(vr::VROverlayHandle_t ulOverlayHandle, float * pfRadians)`

Valve:

```text
Returns the overlay's set pre-curve pitch angle (in radians).
```

## `SetOverlayTextureColorSpace`

```rust
fn set_overlay_texture_color_space(&self, overlay_handle: VROverlayHandle_t, texture_color_space: EColorSpace) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTextureColorSpace(vr::VROverlayHandle_t ulOverlayHandle, vr::EColorSpace eTextureColorSpace)`

Valve:

```text
Sets the colorspace the overlay texture's data is in.  Defaults to 'auto'.
If the texture needs to be resolved, you should call SetOverlayTexture with the appropriate colorspace instead.
```

## `GetOverlayTextureColorSpace`

```rust
fn get_overlay_texture_color_space(&self, overlay_handle: VROverlayHandle_t) -> Result<EColorSpace>
```

C++: `vr::EVROverlayError GetOverlayTextureColorSpace(vr::VROverlayHandle_t ulOverlayHandle, vr::EColorSpace * peTextureColorSpace)`

Valve:

```text
Gets the overlay's current colorspace setting.
```

## `SetOverlayTextureBounds`

```rust
fn set_overlay_texture_bounds(&self, overlay_handle: VROverlayHandle_t, overlay_texture_bounds: &VRTextureBounds_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTextureBounds(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::VRTextureBounds_t * pOverlayTextureBounds)`

Valve:

```text
Sets the part of the texture to use for the overlay. UV Min is the upper left corner and UV Max is the lower right corner.
```

## `GetOverlayTextureBounds`

```rust
fn get_overlay_texture_bounds(&self, overlay_handle: VROverlayHandle_t) -> Result<VRTextureBounds_t>
```

C++: `vr::EVROverlayError GetOverlayTextureBounds(vr::VROverlayHandle_t ulOverlayHandle, struct vr::VRTextureBounds_t * pOverlayTextureBounds)`

Valve:

```text
Gets the part of the texture to use for the overlay. UV Min is the upper left corner and UV Max is the lower right corner.
```

## `GetOverlayTransformType`

```rust
fn get_overlay_transform_type(&self, overlay_handle: VROverlayHandle_t) -> Result<VROverlayTransformType>
```

C++: `vr::EVROverlayError GetOverlayTransformType(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayTransformType * peTransformType)`

Valve:

```text
Returns the transform type of this overlay.
```

## `SetOverlayTransformAbsolute`

```rust
fn set_overlay_transform_absolute(&self, overlay_handle: VROverlayHandle_t, tracking_origin: ETrackingUniverseOrigin, tracking_origin_to_overlay_transform: &HmdMatrix34_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTransformAbsolute(vr::VROverlayHandle_t ulOverlayHandle, vr::ETrackingUniverseOrigin eTrackingOrigin, const struct vr::HmdMatrix34_t * pmatTrackingOriginToOverlayTransform)`

Valve:

```text
Sets the transform to absolute tracking origin.
```

## `GetOverlayTransformAbsolute`

```rust
fn get_overlay_transform_absolute(&self, overlay_handle: VROverlayHandle_t) -> Result<(ETrackingUniverseOrigin, HmdMatrix34_t)>
```

C++: `vr::EVROverlayError GetOverlayTransformAbsolute(vr::VROverlayHandle_t ulOverlayHandle, vr::ETrackingUniverseOrigin * peTrackingOrigin, struct vr::HmdMatrix34_t * pmatTrackingOriginToOverlayTransform)`

Valve:

```text
Gets the transform if it is absolute. Returns an error if the transform is some other type.
```

## `SetOverlayTransformTrackedDeviceRelative`

```rust
fn set_overlay_transform_tracked_device_relative(&self, overlay_handle: VROverlayHandle_t, tracked_device: TrackedDeviceIndex_t, tracked_device_to_overlay_transform: &HmdMatrix34_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTransformTrackedDeviceRelative(vr::VROverlayHandle_t ulOverlayHandle, vr::TrackedDeviceIndex_t unTrackedDevice, const struct vr::HmdMatrix34_t * pmatTrackedDeviceToOverlayTransform)`

Valve:

```text
Sets the transform to relative to the transform of the specified tracked device.
```

## `GetOverlayTransformTrackedDeviceRelative`

```rust
fn get_overlay_transform_tracked_device_relative(&self, overlay_handle: VROverlayHandle_t) -> Result<(TrackedDeviceIndex_t, HmdMatrix34_t)>
```

C++: `vr::EVROverlayError GetOverlayTransformTrackedDeviceRelative(vr::VROverlayHandle_t ulOverlayHandle, vr::TrackedDeviceIndex_t * punTrackedDevice, struct vr::HmdMatrix34_t * pmatTrackedDeviceToOverlayTransform)`

Valve:

```text
Gets the transform if it is relative to a tracked device. Returns an error if the transform is some other type.
```

## `SetOverlayTransformTrackedDeviceComponent`

```rust
fn set_overlay_transform_tracked_device_component(&self, overlay_handle: VROverlayHandle_t, device_index: TrackedDeviceIndex_t, component_name: &str) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTransformTrackedDeviceComponent(vr::VROverlayHandle_t ulOverlayHandle, vr::TrackedDeviceIndex_t unDeviceIndex, const char * pchComponentName)`

Valve:

```text
Sets the transform to draw the overlay on a rendermodel component mesh instead of a quad. This will only draw when the system is
drawing the device. Overlays with this transform type cannot receive mouse events.
```

## `GetOverlayTransformTrackedDeviceComponent`

```rust
fn get_overlay_transform_tracked_device_component(&self, overlay_handle: VROverlayHandle_t) -> Result<(TrackedDeviceIndex_t, String)>
```

C++: `vr::EVROverlayError GetOverlayTransformTrackedDeviceComponent(vr::VROverlayHandle_t ulOverlayHandle, vr::TrackedDeviceIndex_t * punDeviceIndex, char * pchComponentName, uint32_t unComponentNameSize)`

Valve:

```text
Gets the transform information when the overlay is rendering on a component.
```

## `SetOverlayTransformCursor`

```rust
fn set_overlay_transform_cursor(&self, cursor_overlay_handle: VROverlayHandle_t, hotspot: &HmdVector2_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTransformCursor(vr::VROverlayHandle_t ulCursorOverlayHandle, const struct vr::HmdVector2_t * pvHotspot)`

Valve:

```text
Sets the hotspot for the specified overlay when that overlay is used as a cursor. These are in texture space with 0,0 in the upper left corner of
the texture and 1,1 in the lower right corner of the texture.
```

## `GetOverlayTransformCursor`

```rust
fn get_overlay_transform_cursor(&self, overlay_handle: VROverlayHandle_t) -> Result<HmdVector2_t>
```

C++: `vr::EVROverlayError GetOverlayTransformCursor(vr::VROverlayHandle_t ulOverlayHandle, struct vr::HmdVector2_t * pvHotspot)`

Valve:

```text
Gets cursor hotspot/transform for the specified overlay
```

## `SetOverlayTransformProjection`

```rust
fn set_overlay_transform_projection(&self, overlay_handle: VROverlayHandle_t, tracking_origin: ETrackingUniverseOrigin, tracking_origin_to_overlay_transform: &HmdMatrix34_t, projection: &VROverlayProjection_t, eye: EVREye) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTransformProjection(vr::VROverlayHandle_t ulOverlayHandle, vr::ETrackingUniverseOrigin eTrackingOrigin, const struct vr::HmdMatrix34_t * pmatTrackingOriginToOverlayTransform, const struct vr::VROverlayProjection_t * pProjection, vr::EVREye eEye)`

Valve:

```text
Sets the overlay as a projection overlay
```

## `SetSubviewPosition`

```rust
fn set_subview_position(&self, overlay_handle: VROverlayHandle_t, x: f32, y: f32) -> Result<()>
```

C++: `vr::EVROverlayError SetSubviewPosition(vr::VROverlayHandle_t ulOverlayHandle, float fX, float fY)`

Valve:

```text
Positions a subview overlay to a position within the parent overlay, from the top-left corners of each overlay, in the pixel coordinate space of the parent standalone overlay.
```

## `ShowOverlay`

```rust
fn show_overlay(&self, overlay_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError ShowOverlay(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Shows the VR overlay. Not applicable for Dashboard Overlays.
```

## `HideOverlay`

```rust
fn hide_overlay(&self, overlay_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError HideOverlay(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Hides the VR overlay. Not applicable for Dashboard Overlays.
```

## `IsOverlayVisible`

```rust
fn is_overlay_visible(&self, overlay_handle: VROverlayHandle_t) -> Result<bool>
```

C++: `bool IsOverlayVisible(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Returns true if the overlay is currently visible, applicable for all overlay types except Dashboard Thumbnail overlays. VREvent_OverlayShown and VREvent_OverlayHidden reflect changes to this value.
```

## `GetTransformForOverlayCoordinates`

```rust
fn get_transform_for_overlay_coordinates(&self, overlay_handle: VROverlayHandle_t, tracking_origin: ETrackingUniverseOrigin, coordinates_in_overlay: HmdVector2_t) -> Result<HmdMatrix34_t>
```

C++: `vr::EVROverlayError GetTransformForOverlayCoordinates(vr::VROverlayHandle_t ulOverlayHandle, vr::ETrackingUniverseOrigin eTrackingOrigin, struct vr::HmdVector2_t coordinatesInOverlay, struct vr::HmdMatrix34_t * pmatTransform)`

Valve:

```text
Get the transform in 3d space associated with a specific 2d point in the overlay's coordinate space (where 0,0 is the lower left). -Z points out of the overlay
```

## `WaitFrameSync`

```rust
fn wait_frame_sync(&self, timeout_ms: u32) -> Result<()>
```

C++: `vr::EVROverlayError WaitFrameSync(uint32_t nTimeoutMs)`

Valve:

```text
This function will block until the top of each frame, and can therefore be used to synchronize with the runtime's update rate.
Note: In non-async mode, some signals may be dropped due to scene app performance, so passing a timeout of 1000/refresh rate
may be useful depending on the overlay app's desired behavior.
```

## `PollNextOverlayEvent`

```rust
fn poll_next_overlay_event(&self, overlay_handle: VROverlayHandle_t) -> Result<Option<Event>>
```

C++: `bool PollNextOverlayEvent(vr::VROverlayHandle_t ulOverlayHandle, struct vr::VREvent_t * pEvent, uint32_t uncbVREvent)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true and fills the event with the next event on the overlay's event queue, if there is one.
If there are no events this method returns false. uncbVREvent should be the size in bytes of the VREvent_t struct
```

## `GetOverlayInputMethod`

```rust
fn get_overlay_input_method(&self, overlay_handle: VROverlayHandle_t) -> Result<VROverlayInputMethod>
```

C++: `vr::EVROverlayError GetOverlayInputMethod(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayInputMethod * peInputMethod)`

Valve:

```text
Returns the current input settings for the specified overlay.
```

## `SetOverlayInputMethod`

```rust
fn set_overlay_input_method(&self, overlay_handle: VROverlayHandle_t, input_method: VROverlayInputMethod) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayInputMethod(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayInputMethod eInputMethod)`

Valve:

```text
Sets the input settings for the specified overlay.
```

## `GetOverlayMouseScale`

```rust
fn get_overlay_mouse_scale(&self, overlay_handle: VROverlayHandle_t) -> Result<HmdVector2_t>
```

C++: `vr::EVROverlayError GetOverlayMouseScale(vr::VROverlayHandle_t ulOverlayHandle, struct vr::HmdVector2_t * pvecMouseScale)`

Valve:

```text
Gets the mouse scaling factor that is used for mouse events. The actual texture may be a different size, but this is
typically the size of the underlying UI in pixels.
```

## `SetOverlayMouseScale`

```rust
fn set_overlay_mouse_scale(&self, overlay_handle: VROverlayHandle_t, mouse_scale: &HmdVector2_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayMouseScale(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::HmdVector2_t * pvecMouseScale)`

Valve:

```text
Sets the mouse scaling factor that is used for mouse events. The actual texture may be a different size, but this is
typically the size of the underlying UI in pixels (not in world space).
```

## `ComputeOverlayIntersection`

```rust
fn compute_overlay_intersection(&self, overlay_handle: VROverlayHandle_t, params: &VROverlayIntersectionParams_t) -> Result<Option<VROverlayIntersectionResults_t>>
```

C++: `bool ComputeOverlayIntersection(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::VROverlayIntersectionParams_t * pParams, struct vr::VROverlayIntersectionResults_t * pResults)`

Returns `None` when the call returns `false`.

Valve:

```text
Computes the overlay-space pixel coordinates of where the ray intersects the overlay with the
specified settings. Returns false if there is no intersection.
```

## `IsHoverTargetOverlay`

```rust
fn is_hover_target_overlay(&self, overlay_handle: VROverlayHandle_t) -> Result<bool>
```

C++: `bool IsHoverTargetOverlay(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Returns true if the specified overlay is the hover target. An overlay is the hover target when it is the last overlay "moused over"
by the virtual mouse pointer
```

## `SetOverlayIntersectionMask`

```rust
fn set_overlay_intersection_mask(&self, overlay_handle: VROverlayHandle_t, mask_primitives: &[VROverlayIntersectionMaskPrimitive_t]) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayIntersectionMask(vr::VROverlayHandle_t ulOverlayHandle, struct vr::VROverlayIntersectionMaskPrimitive_t * pMaskPrimitives, uint32_t unNumMaskPrimitives, uint32_t unPrimitiveSize)`

Valve:

```text
Sets a list of primitives to be used for controller ray intersection
typically the size of the underlying UI in pixels (not in world space).
```

## `TriggerLaserMouseHapticVibration`

```rust
fn trigger_laser_mouse_haptic_vibration(&self, overlay_handle: VROverlayHandle_t, duration_seconds: f32, frequency: f32, amplitude: f32) -> Result<()>
```

C++: `vr::EVROverlayError TriggerLaserMouseHapticVibration(vr::VROverlayHandle_t ulOverlayHandle, float fDurationSeconds, float fFrequency, float fAmplitude)`

Valve:

```text
Triggers a haptic event on the laser mouse controller for the specified overlay
```

## `SetOverlayCursor`

```rust
fn set_overlay_cursor(&self, overlay_handle: VROverlayHandle_t, cursor_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayCursor(vr::VROverlayHandle_t ulOverlayHandle, vr::VROverlayHandle_t ulCursorHandle)`

Valve:

```text
Sets the cursor to use for the specified overlay. This will be drawn instead of the generic blob when the laser mouse is pointed at the specified overlay
```

## `SetOverlayCursorPositionOverride`

```rust
fn set_overlay_cursor_position_override(&self, overlay_handle: VROverlayHandle_t, cursor: &HmdVector2_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayCursorPositionOverride(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::HmdVector2_t * pvCursor)`

Valve:

```text
Sets the override cursor position to use for this overlay in overlay mouse coordinates. This position will be used to draw the cursor
instead of whatever the laser mouse cursor position is.
```

## `ClearOverlayCursorPositionOverride`

```rust
fn clear_overlay_cursor_position_override(&self, overlay_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError ClearOverlayCursorPositionOverride(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Clears the override cursor position for this overlay
```

## `SetOverlayTexture`

```rust
fn set_overlay_texture(&self, overlay_handle: VROverlayHandle_t, texture: &Texture_t) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayTexture(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::Texture_t * pTexture)`

Valve:

```text
Texture to draw for the overlay. This function can only be called by the overlay's creator or renderer process (see SetOverlayRenderingPid) .
OpenGL dirty state:
glBindTexture
```

## `ClearOverlayTexture`

```rust
fn clear_overlay_texture(&self, overlay_handle: VROverlayHandle_t) -> Result<()>
```

C++: `vr::EVROverlayError ClearOverlayTexture(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Use this to tell the overlay system to release the texture set for this overlay.
```

## `SetOverlayRaw`

```rust
unsafe fn set_overlay_raw(&self, overlay_handle: VROverlayHandle_t, buffer: *mut c_void, width: u32, height: u32, bytes_per_pixel: u32) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayRaw(vr::VROverlayHandle_t ulOverlayHandle, void * pvBuffer, uint32_t unWidth, uint32_t unHeight, uint32_t unBytesPerPixel)`

Valve:

```text
Separate interface for providing the data as a stream of bytes, but there is an upper bound on data
that can be sent. This function can only be called by the overlay's renderer process.
```

## `SetOverlayFromFile`

```rust
fn set_overlay_from_file(&self, overlay_handle: VROverlayHandle_t, file_path: &str) -> Result<()>
```

C++: `vr::EVROverlayError SetOverlayFromFile(vr::VROverlayHandle_t ulOverlayHandle, const char * pchFilePath)`

Valve:

```text
Separate interface for providing the image through a filename: can be png or jpg, and should not be bigger than 1920x1080.
This function can only be called by the overlay's renderer process
```

## `GetOverlayTexture`

```rust
unsafe fn get_overlay_texture(&self, overlay_handle: VROverlayHandle_t, native_texture_handle: *mut *mut c_void, native_texture_ref: *mut c_void) -> Result<(u32, u32, u32, ETextureType, EColorSpace, VRTextureBounds_t)>
```

C++: `vr::EVROverlayError GetOverlayTexture(vr::VROverlayHandle_t ulOverlayHandle, void ** pNativeTextureHandle, void * pNativeTextureRef, uint32_t * pWidth, uint32_t * pHeight, uint32_t * pNativeFormat, vr::ETextureType * pAPIType, vr::EColorSpace * pColorSpace, struct vr::VRTextureBounds_t * pTextureBounds)`

Valve:

```text
Get the native texture handle/device for an overlay you have created.
On windows this handle will be a ID3D11ShaderResourceView with a ID3D11Texture2D bound.
The texture will always be sized to match the backing texture you supplied in SetOverlayTexture above.
You MUST call ReleaseNativeOverlayHandle() with pNativeTextureHandle once you are done with this texture.
pNativeTextureHandle is an OUTPUT, it will be a pointer to a ID3D11ShaderResourceView *.
pNativeTextureRef is an INPUT and should be a ID3D11Resource *. The device used by pNativeTextureRef will be used to bind pNativeTextureHandle.
```

## `ReleaseNativeOverlayHandle`

```rust
unsafe fn release_native_overlay_handle(&self, overlay_handle: VROverlayHandle_t, native_texture_handle: *mut c_void) -> Result<()>
```

C++: `vr::EVROverlayError ReleaseNativeOverlayHandle(vr::VROverlayHandle_t ulOverlayHandle, void * pNativeTextureHandle)`

Valve:

```text
Release the pNativeTextureHandle provided from the GetOverlayTexture call, this allows the system to free the underlying GPU resources for this object,
so only do it once you stop rendering this texture.
```

## `GetOverlayTextureSize`

```rust
fn get_overlay_texture_size(&self, overlay_handle: VROverlayHandle_t) -> Result<(u32, u32)>
```

C++: `vr::EVROverlayError GetOverlayTextureSize(vr::VROverlayHandle_t ulOverlayHandle, uint32_t * pWidth, uint32_t * pHeight)`

Valve:

```text
Get the size of the overlay texture
```

## `CreateDashboardOverlay`

```rust
fn create_dashboard_overlay(&self, overlay_key: &str, overlay_friendly_name: &str) -> Result<(VROverlayHandle_t, VROverlayHandle_t)>
```

C++: `vr::EVROverlayError CreateDashboardOverlay(const char * pchOverlayKey, const char * pchOverlayFriendlyName, vr::VROverlayHandle_t * pMainHandle, vr::VROverlayHandle_t * pThumbnailHandle)`

Valve:

```text
Creates a dashboard overlay and returns its handle
```

## `IsDashboardVisible`

```rust
fn is_dashboard_visible(&self) -> Result<bool>
```

C++: `bool IsDashboardVisible()`

Valve:

```text
Returns true if the dashboard is visible
```

## `IsActiveDashboardOverlay`

```rust
fn is_active_dashboard_overlay(&self, overlay_handle: VROverlayHandle_t) -> Result<bool>
```

C++: `bool IsActiveDashboardOverlay(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
returns true if the dashboard is visible and the specified overlay is the active system Overlay
```

## `SetDashboardOverlaySceneProcess`

```rust
fn set_dashboard_overlay_scene_process(&self, overlay_handle: VROverlayHandle_t, process_id: u32) -> Result<()>
```

C++: `vr::EVROverlayError SetDashboardOverlaySceneProcess(vr::VROverlayHandle_t ulOverlayHandle, uint32_t unProcessId)`

Valve:

```text
Sets the dashboard overlay to only appear when the specified process ID has scene focus
```

## `GetDashboardOverlaySceneProcess`

```rust
fn get_dashboard_overlay_scene_process(&self, overlay_handle: VROverlayHandle_t) -> Result<u32>
```

C++: `vr::EVROverlayError GetDashboardOverlaySceneProcess(vr::VROverlayHandle_t ulOverlayHandle, uint32_t * punProcessId)`

Valve:

```text
Gets the process ID that this dashboard overlay requires to have scene focus
```

## `ShowDashboard`

```rust
fn show_dashboard(&self, overlay_to_show: Option<&str>) -> Result<()>
```

C++: `void ShowDashboard(const char * pchOverlayToShow)`

`overlay_to_show`: `None` passes NULL.

Valve:

```text
Shows the dashboard.
```

## `GetPrimaryDashboardDevice`

```rust
fn get_primary_dashboard_device(&self) -> Result<TrackedDeviceIndex_t>
```

C++: `vr::TrackedDeviceIndex_t GetPrimaryDashboardDevice()`

Valve:

```text
Returns the tracked device index that has the laser pointer in the dashboard, or the last one that was used.
```

## `ShowKeyboard`

```rust
fn show_keyboard(&self, input_mode: EGamepadTextInputMode, line_input_mode: EGamepadTextInputLineMode, flags: u32, description: &str, char_max: u32, existing_text: &str, user_value: u64) -> Result<()>
```

C++: `vr::EVROverlayError ShowKeyboard(vr::EGamepadTextInputMode eInputMode, vr::EGamepadTextInputLineMode eLineInputMode, uint32_t unFlags, const char * pchDescription, uint32_t unCharMax, const char * pchExistingText, uint64_t uUserValue)`

Valve:

```text
Show the virtual keyboard to accept input. In most cases, you should pass KeyboardFlag_Modal to enable modal overlay
behavior on the keyboard itself. See EKeyboardFlags for more.
```

## `ShowKeyboardForOverlay`

```rust
fn show_keyboard_for_overlay(&self, overlay_handle: VROverlayHandle_t, input_mode: EGamepadTextInputMode, line_input_mode: EGamepadTextInputLineMode, flags: u32, description: &str, char_max: u32, existing_text: &str, user_value: u64) -> Result<()>
```

C++: `vr::EVROverlayError ShowKeyboardForOverlay(vr::VROverlayHandle_t ulOverlayHandle, vr::EGamepadTextInputMode eInputMode, vr::EGamepadTextInputLineMode eLineInputMode, uint32_t unFlags, const char * pchDescription, uint32_t unCharMax, const char * pchExistingText, uint64_t uUserValue)`

Valve:

```text
Show the virtual keyboard to accept input for an overlay. In most cases, you should pass KeyboardFlag_Modal to enable modal
overlay behavior on the keyboard itself. See EKeyboardFlags for more.
```

## `GetKeyboardText`

```rust
fn get_keyboard_text(&self) -> Result<String>
```

C++: `uint32_t GetKeyboardText(char * pchText, uint32_t cchText)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Get the text that was entered into the text input *
```

## `HideKeyboard`

```rust
fn hide_keyboard(&self) -> Result<()>
```

C++: `void HideKeyboard()`

Valve:

```text
Hide the virtual keyboard *
```

## `SetKeyboardTransformAbsolute`

```rust
fn set_keyboard_transform_absolute(&self, tracking_origin: ETrackingUniverseOrigin, tracking_origin_to_keyboard_transform: &HmdMatrix34_t) -> Result<()>
```

C++: `void SetKeyboardTransformAbsolute(vr::ETrackingUniverseOrigin eTrackingOrigin, const struct vr::HmdMatrix34_t * pmatTrackingOriginToKeyboardTransform)`

Valve:

```text
Set the position of the keyboard in world space *
```

## `SetKeyboardPositionForOverlay`

```rust
fn set_keyboard_position_for_overlay(&self, overlay_handle: VROverlayHandle_t, avoid_rect: HmdRect2_t) -> Result<()>
```

C++: `void SetKeyboardPositionForOverlay(vr::VROverlayHandle_t ulOverlayHandle, struct vr::HmdRect2_t avoidRect)`

Valve:

```text
Set the position of the keyboard in overlay space by telling it to avoid a rectangle in the overlay. Rectangle coords have (0,0) in the bottom left *
```

## `ShowMessageOverlay`

```rust
fn show_message_overlay(&self, text: &str, caption: &str, button0_text: &str, button1_text: Option<&str>, button2_text: Option<&str>, button3_text: Option<&str>) -> Result<VRMessageOverlayResponse>
```

C++: `vr::VRMessageOverlayResponse ShowMessageOverlay(const char * pchText, const char * pchCaption, const char * pchButton0Text, const char * pchButton1Text, const char * pchButton2Text, const char * pchButton3Text)`

`button1_text`: `None` passes NULL.

`button2_text`: `None` passes NULL.

`button3_text`: `None` passes NULL.

Valve:

```text
Show the message overlay. This will block and return you a result. *
```

## `CloseMessageOverlay`

```rust
fn close_message_overlay(&self) -> Result<()>
```

C++: `void CloseMessageOverlay()`

Valve:

```text
If the calling process owns the overlay and it's open, this will close it. *
```

