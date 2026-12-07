# Compositor (`IVRCompositor_029`)

Rust: `rsvr_openvr::Compositor`, from `ctx.compositor()`. Raw table: `sys::IVRCompositor_FnTable`.

## `SetTrackingSpace`

```rust
fn set_tracking_space(&self, origin: ETrackingUniverseOrigin) -> Result<()>
```

C++: `void SetTrackingSpace(vr::ETrackingUniverseOrigin eOrigin)`

Valve:

```text
Sets tracking space returned by WaitGetPoses
```

## `GetTrackingSpace`

```rust
fn get_tracking_space(&self) -> Result<ETrackingUniverseOrigin>
```

C++: `vr::ETrackingUniverseOrigin GetTrackingSpace()`

Valve:

```text
Gets current tracking space returned by WaitGetPoses
```

## `WaitGetPoses`

```rust
fn wait_get_poses(&self, render_pose_array: &mut [TrackedDevicePose_t], game_pose_array: &mut [TrackedDevicePose_t]) -> Result<()>
```

C++: `vr::EVRCompositorError WaitGetPoses(struct vr::TrackedDevicePose_t * pRenderPoseArray, uint32_t unRenderPoseArrayCount, struct vr::TrackedDevicePose_t * pGamePoseArray, uint32_t unGamePoseArrayCount)`

Valve:

```text
Scene applications should call this function to get poses to render with (and optionally poses predicted an additional frame out to use for gameplay).
This function will block until "running start" milliseconds before the start of the frame, and should be called at the last moment before needing to
start rendering.
Return codes:
- IsNotSceneApplication (make sure to call VR_Init with VRApplicaiton_Scene)
- DoNotHaveFocus (some other app has taken focus - this will throttle the call to 10hz to reduce the impact on that app)
```

## `GetLastPoses`

```rust
fn get_last_poses(&self, render_pose_array: &mut [TrackedDevicePose_t], game_pose_array: &mut [TrackedDevicePose_t]) -> Result<()>
```

C++: `vr::EVRCompositorError GetLastPoses(struct vr::TrackedDevicePose_t * pRenderPoseArray, uint32_t unRenderPoseArrayCount, struct vr::TrackedDevicePose_t * pGamePoseArray, uint32_t unGamePoseArrayCount)`

Valve:

```text
Get the last set of poses returned by WaitGetPoses.
```

## `GetLastPoseForTrackedDeviceIndex`

```rust
fn get_last_pose_for_tracked_device_index(&self, device_index: TrackedDeviceIndex_t) -> Result<(TrackedDevicePose_t, TrackedDevicePose_t)>
```

C++: `vr::EVRCompositorError GetLastPoseForTrackedDeviceIndex(vr::TrackedDeviceIndex_t unDeviceIndex, struct vr::TrackedDevicePose_t * pOutputPose, struct vr::TrackedDevicePose_t * pOutputGamePose)`

Valve:

```text
Interface for accessing last set of poses returned by WaitGetPoses one at a time.
Returns VRCompositorError_IndexOutOfRange if unDeviceIndex not less than k_unMaxTrackedDeviceCount otherwise VRCompositorError_None.
It is okay to pass NULL for either pose if you only want one of the values.
```

## `GetSubmitTexture`

```rust
fn get_submit_texture(&self, usage: EVRCompositorTextureUsage, texture: &Texture_t, bounds: &VRTextureBounds_t, submit_flags: EVRSubmitFlags) -> Result<(Texture_t, bool)>
```

C++: `vr::EVRCompositorError GetSubmitTexture(struct vr::Texture_t * pOutTexture, bool * pNeedsFlush, vr::EVRCompositorTextureUsage eUsage, const struct vr::Texture_t * pTexture, const struct vr::VRTextureBounds_t * pBounds, vr::EVRSubmitFlags nSubmitFlags)`

Valve:

```text
Get the shared texture to copy into for submitting frames.
```

## `Submit`

```rust
fn submit(&self, eye: EVREye, texture: &Texture_t, bounds: &VRTextureBounds_t, submit_flags: EVRSubmitFlags) -> Result<()>
```

C++: `vr::EVRCompositorError Submit(vr::EVREye eEye, const struct vr::Texture_t * pTexture, const struct vr::VRTextureBounds_t * pBounds, vr::EVRSubmitFlags nSubmitFlags)`

Valve:

```text
Updated scene texture to display. If pBounds is NULL the entire texture will be used.  If called from an OpenGL app, consider adding a glFlush after
Submitting both frames to signal the driver to start processing, otherwise it may wait until the command buffer fills up, causing the app to miss frames.
OpenGL dirty state:
glBindTexture
Return codes:
- IsNotSceneApplication (make sure to call VR_Init with VRApplicaiton_Scene)
- DoNotHaveFocus (some other app has taken focus)
- TextureIsOnWrongDevice (application did not use proper AdapterIndex - see IVRSystem.GetDXGIOutputInfo)
- SharedTexturesNotSupported (application needs to call CreateDXGIFactory1 or later before creating DX device)
- TextureUsesUnsupportedFormat (scene textures must be compatible with DXGI sharing rules - e.g. uncompressed, no mips, etc.)
- InvalidTexture (usually means bad arguments passed in)
- AlreadySubmitted (app has submitted two left textures or two right textures in a single frame - i.e. before calling WaitGetPoses again)
```

## `SubmitWithArrayIndex`

```rust
fn submit_with_array_index(&self, eye: EVREye, texture: &Texture_t, texture_array_index: u32, bounds: &VRTextureBounds_t, submit_flags: EVRSubmitFlags) -> Result<()>
```

C++: `vr::EVRCompositorError SubmitWithArrayIndex(vr::EVREye eEye, const struct vr::Texture_t * pTexture, uint32_t unTextureArrayIndex, const struct vr::VRTextureBounds_t * pBounds, vr::EVRSubmitFlags nSubmitFlags)`

## `ClearLastSubmittedFrame`

```rust
fn clear_last_submitted_frame(&self) -> Result<()>
```

C++: `void ClearLastSubmittedFrame()`

Valve:

```text
Clears the frame that was sent with the last call to Submit. This will cause the
compositor to show the grid until Submit is called again.
```

## `PostPresentHandoff`

```rust
fn post_present_handoff(&self) -> Result<()>
```

C++: `void PostPresentHandoff()`

Valve:

```text
Call immediately after presenting your app's window (i.e. companion window) to unblock the compositor.
This is an optional call, which only needs to be used if you can't instead call WaitGetPoses immediately after Present.
For example, if your engine's render and game loop are not on separate threads, or blocking the render thread until 3ms before the next vsync would
introduce a deadlock of some sort.  This function tells the compositor that you have finished all rendering after having Submitted buffers for both
eyes, and it is free to start its rendering work.  This should only be called from the same thread you are rendering on.
```

## `GetFrameTiming`

```rust
fn get_frame_timing(&self, frames_ago: u32) -> Result<Option<Compositor_FrameTiming>>
```

C++: `bool GetFrameTiming(struct vr::Compositor_FrameTiming * pTiming, uint32_t unFramesAgo)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true if timing data is filled it.  Sets oldest timing info if nFramesAgo is larger than the stored history.
Be sure to set timing.size = sizeof(Compositor_FrameTiming) on struct passed in before calling this function.
```

## `GetFrameTimings`

```rust
fn get_frame_timings(&self, timing: &mut [Compositor_FrameTiming]) -> Result<u32>
```

C++: `uint32_t GetFrameTimings(struct vr::Compositor_FrameTiming * pTiming, uint32_t nFrames)`

Valve:

```text
Interface for copying a range of timing data.  Frames are returned in ascending order (oldest to newest) with the last being the most recent frame.
Only the first entry's m_nSize needs to be set, as the rest will be inferred from that.  Returns total number of entries filled out.
```

## `GetFrameTimeRemaining`

```rust
fn get_frame_time_remaining(&self) -> Result<f32>
```

C++: `float GetFrameTimeRemaining()`

Valve:

```text
Returns the time in seconds left in the current (as identified by FrameTiming's frameIndex) frame.
Due to "running start", this value may roll over to the next frame before ever reaching 0.0.
```

## `GetCumulativeStats`

```rust
fn get_cumulative_stats(&self) -> Result<Compositor_CumulativeStats>
```

C++: `void GetCumulativeStats(struct vr::Compositor_CumulativeStats * pStats, uint32_t nStatsSizeInBytes)`

Valve:

```text
Fills out stats accumulated for the last connected application.  Pass in sizeof( Compositor_CumulativeStats ) as second parameter.
```

## `FadeToColor`

```rust
fn fade_to_color(&self, seconds: f32, red: f32, green: f32, blue: f32, alpha: f32, background: bool) -> Result<()>
```

C++: `void FadeToColor(float fSeconds, float fRed, float fGreen, float fBlue, float fAlpha, bool bBackground)`

Valve:

```text
Fades the view on the HMD to the specified color. The fade will take fSeconds, and the color values are between
0.0 and 1.0. This color is faded on top of the scene based on the alpha parameter. Removing the fade color instantly
would be FadeToColor( 0.0, 0.0, 0.0, 0.0, 0.0 ).  Values are in un-premultiplied alpha space.
```

## `GetCurrentFadeColor`

```rust
fn get_current_fade_color(&self, background: bool) -> Result<HmdColor_t>
```

C++: `struct vr::HmdColor_t GetCurrentFadeColor(bool bBackground)`

Valve:

```text
Get current fade color value.
```

## `FadeGrid`

```rust
fn fade_grid(&self, seconds: f32, fade_grid_in: bool) -> Result<()>
```

C++: `void FadeGrid(float fSeconds, bool bFadeGridIn)`

Valve:

```text
Fading the Grid in or out in fSeconds
```

## `GetCurrentGridAlpha`

```rust
fn get_current_grid_alpha(&self) -> Result<f32>
```

C++: `float GetCurrentGridAlpha()`

Valve:

```text
Get current alpha value of grid.
```

## `SetSkyboxOverride`

```rust
fn set_skybox_override(&self, textures: &[Texture_t]) -> Result<()>
```

C++: `vr::EVRCompositorError SetSkyboxOverride(const struct vr::Texture_t * pTextures, uint32_t unTextureCount)`

Valve:

```text
Override the skybox used in the compositor (e.g. for during level loads when the app can't feed scene images fast enough)
Order is Front, Back, Left, Right, Top, Bottom.  If only a single texture is passed, it is assumed in lat-long format.
If two are passed, it is assumed a lat-long stereo pair.
```

## `ClearSkyboxOverride`

```rust
fn clear_skybox_override(&self) -> Result<()>
```

C++: `void ClearSkyboxOverride()`

Valve:

```text
Resets compositor skybox back to defaults.
```

## `CompositorBringToFront`

```rust
fn compositor_bring_to_front(&self) -> Result<()>
```

C++: `void CompositorBringToFront()`

Valve:

```text
Brings the compositor window to the front. This is useful for covering any other window that may be on the HMD
and is obscuring the compositor window.
```

## `CompositorGoToBack`

```rust
fn compositor_go_to_back(&self) -> Result<()>
```

C++: `void CompositorGoToBack()`

Valve:

```text
Pushes the compositor window to the back. This is useful for allowing other applications to draw directly to the HMD.
```

## `CompositorQuit`

```rust
fn compositor_quit(&self) -> Result<()>
```

C++: `void CompositorQuit()`

Valve:

```text
DEPRECATED: Tells the compositor process to clean up and exit. You do not need to call this function at shutdown.
Under normal circumstances the compositor will manage its own life cycle based on what applications are running.
```

## `IsFullscreen`

```rust
fn is_fullscreen(&self) -> Result<bool>
```

C++: `bool IsFullscreen()`

Valve:

```text
Return whether the compositor is fullscreen
```

## `GetCurrentSceneFocusProcess`

```rust
fn get_current_scene_focus_process(&self) -> Result<u32>
```

C++: `uint32_t GetCurrentSceneFocusProcess()`

Valve:

```text
Returns the process ID of the process that is currently rendering the scene
```

## `GetLastFrameRenderer`

```rust
fn get_last_frame_renderer(&self) -> Result<u32>
```

C++: `uint32_t GetLastFrameRenderer()`

Valve:

```text
Returns the process ID of the process that rendered the last frame (or 0 if the compositor itself rendered the frame.)
Returns 0 when fading out from an app and the app's process Id when fading into an app.
```

## `CanRenderScene`

```rust
fn can_render_scene(&self) -> Result<bool>
```

C++: `bool CanRenderScene()`

Valve:

```text
Returns true if the current process has the scene focus
```

## `ShowMirrorWindow`

```rust
fn show_mirror_window(&self) -> Result<()>
```

C++: `void ShowMirrorWindow()`

Valve:

```text
DEPRECATED: Opens the headset view (as either a window or docked widget depending on user's preferences) that displays what the user
sees in the headset.
```

## `HideMirrorWindow`

```rust
fn hide_mirror_window(&self) -> Result<()>
```

C++: `void HideMirrorWindow()`

Valve:

```text
DEPRECATED: Closes the headset view, either as a window or docked widget.
```

## `IsMirrorWindowVisible`

```rust
fn is_mirror_window_visible(&self) -> Result<bool>
```

C++: `bool IsMirrorWindowVisible()`

Valve:

```text
DEPRECATED: Returns true if the headset view (either as a window or docked widget) is shown.
```

## `CompositorDumpImages`

```rust
fn compositor_dump_images(&self) -> Result<()>
```

C++: `void CompositorDumpImages()`

Valve:

```text
Writes back buffer and stereo left/right pair from the application to a 'screenshots' folder in the SteamVR runtime root.
```

## `ShouldAppRenderWithLowResources`

```rust
fn should_app_render_with_low_resources(&self) -> Result<bool>
```

C++: `bool ShouldAppRenderWithLowResources()`

Valve:

```text
Let an app know it should be rendering with low resources.
```

## `ForceInterleavedReprojectionOn`

```rust
fn force_interleaved_reprojection_on(&self, r#override: bool) -> Result<()>
```

C++: `void ForceInterleavedReprojectionOn(bool bOverride)`

Valve:

```text
Override interleaved reprojection logic to force on.
```

## `ForceReconnectProcess`

```rust
fn force_reconnect_process(&self) -> Result<()>
```

C++: `void ForceReconnectProcess()`

Valve:

```text
Force reconnecting to the compositor process.
```

## `SuspendRendering`

```rust
fn suspend_rendering(&self, suspend: bool) -> Result<()>
```

C++: `void SuspendRendering(bool bSuspend)`

Valve:

```text
Temporarily suspends rendering (useful for finer control over scene transitions).
```

## `GetMirrorTextureD3D11`

```rust
unsafe fn get_mirror_texture_d3_d11(&self, eye: EVREye, d3_d11_device_or_resource: *mut c_void, d3_d11_shader_resource_view: *mut *mut c_void) -> Result<()>
```

C++: `vr::EVRCompositorError GetMirrorTextureD3D11(vr::EVREye eEye, void * pD3D11DeviceOrResource, void ** ppD3D11ShaderResourceView)`

Valve:

```text
Opens a shared D3D11 texture with the undistorted composited image for each eye.  Use ReleaseMirrorTextureD3D11 when finished
instead of calling Release on the resource itself.
```

## `ReleaseMirrorTextureD3D11`

```rust
unsafe fn release_mirror_texture_d3_d11(&self, d3_d11_shader_resource_view: *mut c_void) -> Result<()>
```

C++: `void ReleaseMirrorTextureD3D11(void * pD3D11ShaderResourceView)`

## `GetMirrorTextureGL`

```rust
fn get_mirror_texture_gl(&self, eye: EVREye) -> Result<(glUInt_t, glSharedTextureHandle_t)>
```

C++: `vr::EVRCompositorError GetMirrorTextureGL(vr::EVREye eEye, vr::glUInt_t * pglTextureId, vr::glSharedTextureHandle_t * pglSharedTextureHandle)`

Valve:

```text
Access to mirror textures from OpenGL.
```

## `ReleaseSharedGLTexture`

```rust
fn release_shared_gl_texture(&self, gl_texture_id: glUInt_t, gl_shared_texture_handle: glSharedTextureHandle_t) -> Result<bool>
```

C++: `bool ReleaseSharedGLTexture(vr::glUInt_t glTextureId, vr::glSharedTextureHandle_t glSharedTextureHandle)`

## `LockGLSharedTextureForAccess`

```rust
fn lock_gl_shared_texture_for_access(&self, gl_shared_texture_handle: glSharedTextureHandle_t) -> Result<()>
```

C++: `void LockGLSharedTextureForAccess(vr::glSharedTextureHandle_t glSharedTextureHandle)`

## `UnlockGLSharedTextureForAccess`

```rust
fn unlock_gl_shared_texture_for_access(&self, gl_shared_texture_handle: glSharedTextureHandle_t) -> Result<()>
```

C++: `void UnlockGLSharedTextureForAccess(vr::glSharedTextureHandle_t glSharedTextureHandle)`

## `GetVulkanInstanceExtensionsRequired`

```rust
fn get_vulkan_instance_extensions_required(&self) -> Result<String>
```

C++: `uint32_t GetVulkanInstanceExtensionsRequired(char * pchValue, uint32_t unBufferSize)`

String output: retried with the size OpenVR asks for.

Valve:

```text
[Vulkan Only]
return 0. Otherwise it returns the length of the number of bytes necessary to hold this string including the trailing
null.  The string will be a space separated list of-required instance extensions to enable in VkCreateInstance
```

## `GetVulkanDeviceExtensionsRequired`

```rust
unsafe fn get_vulkan_device_extensions_required(&self, physical_device: *mut VkPhysicalDevice_T) -> Result<String>
```

C++: `uint32_t GetVulkanDeviceExtensionsRequired(struct VkPhysicalDevice_T * pPhysicalDevice, char * pchValue, uint32_t unBufferSize)`

String output: retried with the size OpenVR asks for.

Valve:

```text
[Vulkan only]
return 0. Otherwise it returns the length of the number of bytes necessary to hold this string including the trailing
null.  The string will be a space separated list of required device extensions to enable in VkCreateDevice
```

## `SetExplicitTimingMode`

```rust
fn set_explicit_timing_mode(&self, timing_mode: EVRCompositorTimingMode) -> Result<()>
```

C++: `void SetExplicitTimingMode(vr::EVRCompositorTimingMode eTimingMode)`

Valve:

```text
[ Vulkan/D3D12 Only ]
There are two purposes for SetExplicitTimingMode:
1. To get a more accurate GPU timestamp for when the frame begins in Vulkan/D3D12 applications.
2. (Optional) To avoid having WaitGetPoses access the Vulkan queue so that the queue can be accessed from
another thread while WaitGetPoses is executing.
More accurate GPU timestamp for the start of the frame is achieved by the application calling
SubmitExplicitTimingData immediately before its first submission to the Vulkan/D3D12 queue.
This is more accurate because normally this GPU timestamp is recorded during WaitGetPoses.  In D3D11,
WaitGetPoses queues a GPU timestamp write, but it does not actually get submitted to the GPU until the
application flushes.  By using SubmitExplicitTimingData, the timestamp is recorded at the same place for
Vulkan/D3D12 as it is for D3D11, resulting in a more accurate GPU time measurement for the frame.
Avoiding WaitGetPoses accessing the Vulkan queue can be achieved using SetExplicitTimingMode as well.  If this is desired,
the application should set the timing mode to Explicit_ApplicationPerformsPostPresentHandoff and *MUST* call PostPresentHandoff
itself. If these conditions are met, then WaitGetPoses is guaranteed not to access the queue.  Note that PostPresentHandoff
and SubmitExplicitTimingData will access the queue, so only WaitGetPoses becomes safe for accessing the queue from another
thread.
```

## `SubmitExplicitTimingData`

```rust
fn submit_explicit_timing_data(&self) -> Result<()>
```

C++: `vr::EVRCompositorError SubmitExplicitTimingData()`

Valve:

```text
[ Vulkan/D3D12 Only ]
Submit explicit timing data.  When SetExplicitTimingMode is true, this must be called immediately before
the application's first vkQueueSubmit (Vulkan) or ID3D12CommandQueue::ExecuteCommandLists (D3D12) of each frame.
This function will insert a GPU timestamp write just before the application starts its rendering.  This function
will perform a vkQueueSubmit on Vulkan so must not be done simultaneously with VkQueue operations on another thread.
Returns VRCompositorError_RequestFailed if SetExplicitTimingMode is not enabled.
```

## `IsMotionSmoothingEnabled`

```rust
fn is_motion_smoothing_enabled(&self) -> Result<bool>
```

C++: `bool IsMotionSmoothingEnabled()`

Valve:

```text
Indicates whether or not motion smoothing is enabled by the user settings.
If you want to know if motion smoothing actually triggered due to a late frame, check Compositor_FrameTiming
m_nReprojectionFlags & VRCompositor_ReprojectionMotion instead.
```

## `IsMotionSmoothingSupported`

```rust
fn is_motion_smoothing_supported(&self) -> Result<bool>
```

C++: `bool IsMotionSmoothingSupported()`

Valve:

```text
Indicates whether or not motion smoothing is supported by the current hardware.
```

## `IsCurrentSceneFocusAppLoading`

```rust
fn is_current_scene_focus_app_loading(&self) -> Result<bool>
```

C++: `bool IsCurrentSceneFocusAppLoading()`

Valve:

```text
Indicates whether or not the current scene focus app is currently loading.  This is inferred from its use of FadeGrid to
explicitly fade to the compositor to cover up the fact that it cannot render at a sustained full framerate during this time.
```

## `SetStageOverride_Async`

```rust
fn set_stage_override_async(&self, render_model_path: &str, transform: &HmdMatrix34_t, render_settings: &Compositor_StageRenderSettings) -> Result<()>
```

C++: `vr::EVRCompositorError SetStageOverride_Async(const char * pchRenderModelPath, const struct vr::HmdMatrix34_t * pTransform, const struct vr::Compositor_StageRenderSettings * pRenderSettings, uint32_t nSizeOfRenderSettings)`

Valve:

```text
Override the stage model used in the compositor to replace the grid.  RenderModelPath is a full path the an OBJ file to load.
This file will be loaded asynchronously from disk and uploaded to the gpu by the runtime.  Once ready for rendering, the
VREvent StageOverrideReady will be sent.  Use FadeToGrid to reveal.  Call ClearStageOverride to free the associated resources when finished.
```

## `ClearStageOverride`

```rust
fn clear_stage_override(&self) -> Result<()>
```

C++: `void ClearStageOverride()`

Valve:

```text
Resets the stage to its default user specified setting.
```

## `GetCompositorBenchmarkResults`

```rust
fn get_compositor_benchmark_results(&self) -> Result<Option<Compositor_BenchmarkResults>>
```

C++: `bool GetCompositorBenchmarkResults(struct vr::Compositor_BenchmarkResults * pBenchmarkResults, uint32_t nSizeOfBenchmarkResults)`

Returns `None` when the call returns `false`.

Valve:

```text
Returns true if pBenchmarkResults is filled it.  Sets pBenchmarkResults with the result of the compositor benchmark.
nSizeOfBenchmarkResults should be set to sizeof(Compositor_BenchmarkResults)
```

## `GetLastPosePredictionIDs`

```rust
fn get_last_pose_prediction_i_ds(&self) -> Result<(u32, u32)>
```

C++: `vr::EVRCompositorError GetLastPosePredictionIDs(uint32_t * pRenderPosePredictionID, uint32_t * pGamePosePredictionID)`

Valve:

```text
Returns the frame id associated with the poses last returned by WaitGetPoses.  Deltas between IDs correspond to number of headset vsync intervals.
```

## `GetPosesForFrame`

```rust
fn get_poses_for_frame(&self, pose_prediction_id: u32, pose_array: &mut [TrackedDevicePose_t]) -> Result<()>
```

C++: `vr::EVRCompositorError GetPosesForFrame(uint32_t unPosePredictionID, struct vr::TrackedDevicePose_t * pPoseArray, uint32_t unPoseArrayCount)`

Valve:

```text
Get the most up-to-date predicted (or recorded - up to 100ms old) set of poses for a given frame id.
```

