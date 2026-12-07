# Structs and unions (OpenVR SDK v2.15.6)

Rust: `sys::Name`, `#[repr(C)]`, `Default` = all zero. `base` = the C++ base struct.

## HmdMatrix34_t

| Field | Rust type | C type |
|---|---|---|
| `m` | `[[f32; 4]; 3]` | `float [3][4]` |

## HmdMatrix33_t

| Field | Rust type | C type |
|---|---|---|
| `m` | `[[f32; 3]; 3]` | `float [3][3]` |

## HmdMatrix44_t

| Field | Rust type | C type |
|---|---|---|
| `m` | `[[f32; 4]; 4]` | `float [4][4]` |

## HmdVector3_t

| Field | Rust type | C type |
|---|---|---|
| `v` | `[f32; 3]` | `float [3]` |

## HmdVector4_t

| Field | Rust type | C type |
|---|---|---|
| `v` | `[f32; 4]` | `float [4]` |

## HmdVector3d_t

| Field | Rust type | C type |
|---|---|---|
| `v` | `[f64; 3]` | `double [3]` |

## HmdVector2_t

| Field | Rust type | C type |
|---|---|---|
| `v` | `[f32; 2]` | `float [2]` |

## HmdQuaternion_t

| Field | Rust type | C type |
|---|---|---|
| `w` | `f64` | `double` |
| `x` | `f64` | `double` |
| `y` | `f64` | `double` |
| `z` | `f64` | `double` |

## HmdQuaternionf_t

| Field | Rust type | C type |
|---|---|---|
| `w` | `f32` | `float` |
| `x` | `f32` | `float` |
| `y` | `f32` | `float` |
| `z` | `f32` | `float` |

## HmdColor_t

| Field | Rust type | C type |
|---|---|---|
| `r` | `f32` | `float` |
| `g` | `f32` | `float` |
| `b` | `f32` | `float` |
| `a` | `f32` | `float` |

## HmdQuad_t

| Field | Rust type | C type |
|---|---|---|
| `vCorners` | `[HmdVector3_t; 4]` | `struct vr::HmdVector3_t [4]` |

## HmdRect2_t

| Field | Rust type | C type |
|---|---|---|
| `vTopLeft` | `HmdVector2_t` | `struct vr::HmdVector2_t` |
| `vBottomRight` | `HmdVector2_t` | `struct vr::HmdVector2_t` |

## VRBoneTransform_t

| Field | Rust type | C type |
|---|---|---|
| `position` | `HmdVector4_t` | `struct vr::HmdVector4_t` |
| `orientation` | `HmdQuaternionf_t` | `struct vr::HmdQuaternionf_t` |

## VREyeTrackingData_t

| Field | Rust type | C type |
|---|---|---|
| `bActive` | `bool` | `_Bool` |
| `bValid` | `bool` | `_Bool` |
| `bTracked` | `bool` | `_Bool` |
| `vGazeOrigin` | `HmdVector3_t` | `vr::HmdVector3_t` |
| `vGazeTarget` | `HmdVector3_t` | `vr::HmdVector3_t` |

## DistortionCoordinates_t

| Field | Rust type | C type |
|---|---|---|
| `rfRed` | `[f32; 2]` | `float [2]` |
| `rfGreen` | `[f32; 2]` | `float [2]` |
| `rfBlue` | `[f32; 2]` | `float [2]` |

## Texture_t

| Field | Rust type | C type |
|---|---|---|
| `handle` | `*mut c_void` | `void *` |
| `eType` | `ETextureType` | `enum vr::ETextureType` |
| `eColorSpace` | `EColorSpace` | `enum vr::EColorSpace` |

## VRTextureBounds_t

| Field | Rust type | C type |
|---|---|---|
| `uMin` | `f32` | `float` |
| `vMin` | `f32` | `float` |
| `uMax` | `f32` | `float` |
| `vMax` | `f32` | `float` |

## VRTextureWithPose_t

| Field | Rust type | C type |
|---|---|---|
| `base` | `Texture_t` | `Texture_t` |
| `mDeviceToAbsoluteTracking` | `HmdMatrix34_t` | `struct vr::HmdMatrix34_t` |

## VRTextureDepthInfo_t

| Field | Rust type | C type |
|---|---|---|
| `handle` | `*mut c_void` | `void *` |
| `mProjection` | `HmdMatrix44_t` | `struct vr::HmdMatrix44_t` |
| `vRange` | `HmdVector2_t` | `struct vr::HmdVector2_t` |

## VRTextureWithDepth_t

| Field | Rust type | C type |
|---|---|---|
| `base` | `Texture_t` | `Texture_t` |
| `depth` | `VRTextureDepthInfo_t` | `struct vr::VRTextureDepthInfo_t` |

## VRTextureWithPoseAndDepth_t

| Field | Rust type | C type |
|---|---|---|
| `base` | `VRTextureWithPose_t` | `VRTextureWithPose_t` |
| `depth` | `VRTextureDepthInfo_t` | `struct vr::VRTextureDepthInfo_t` |

## VRTextureMotionInfo_t

| Field | Rust type | C type |
|---|---|---|
| `handle` | `*mut c_void` | `void *` |
| `mDeltaPose` | `HmdMatrix44_t` | `struct vr::HmdMatrix44_t` |

## VRTextureWithMotion_t

| Field | Rust type | C type |
|---|---|---|
| `base` | `VRTextureWithPoseAndDepth_t` | `VRTextureWithPoseAndDepth_t` |
| `motion` | `VRTextureMotionInfo_t` | `struct vr::VRTextureMotionInfo_t` |

## DmabufPlane_t

| Field | Rust type | C type |
|---|---|---|
| `unOffset` | `u32` | `uint32_t` |
| `unStride` | `u32` | `uint32_t` |
| `nFd` | `i32` | `int32_t` |

## DmabufAttributes_t

| Field | Rust type | C type |
|---|---|---|
| `pNext` | `*mut c_void` | `void *` |
| `unWidth` | `u32` | `uint32_t` |
| `unHeight` | `u32` | `uint32_t` |
| `unDepth` | `u32` | `uint32_t` |
| `unMipLevels` | `u32` | `uint32_t` |
| `unArrayLayers` | `u32` | `uint32_t` |
| `unSampleCount` | `u32` | `uint32_t` |
| `unFormat` | `u32` | `uint32_t` |
| `ulModifier` | `u64` | `uint64_t` |
| `unPlaneCount` | `u32` | `uint32_t` |
| `plane` | `[DmabufPlane_t; 4]` | `struct vr::DmabufPlane_t [4]` |

## TrackedDevicePose_t

| Field | Rust type | C type |
|---|---|---|
| `mDeviceToAbsoluteTracking` | `HmdMatrix34_t` | `struct vr::HmdMatrix34_t` |
| `vVelocity` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `vAngularVelocity` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `eTrackingResult` | `ETrackingResult` | `enum vr::ETrackingResult` |
| `bPoseIsValid` | `bool` | `_Bool` |
| `bDeviceIsConnected` | `bool` | `_Bool` |

## VRVulkanTextureData_t

| Field | Rust type | C type |
|---|---|---|
| `m_nImage` | `u64` | `uint64_t` |
| `m_pDevice` | `*mut VkDevice_T` | `struct VkDevice_T *` |
| `m_pPhysicalDevice` | `*mut VkPhysicalDevice_T` | `struct VkPhysicalDevice_T *` |
| `m_pInstance` | `*mut VkInstance_T` | `struct VkInstance_T *` |
| `m_pQueue` | `*mut VkQueue_T` | `struct VkQueue_T *` |
| `m_nQueueFamilyIndex` | `u32` | `uint32_t` |
| `m_nWidth` | `u32` | `uint32_t` |
| `m_nHeight` | `u32` | `uint32_t` |
| `m_nFormat` | `u32` | `uint32_t` |
| `m_nSampleCount` | `u32` | `uint32_t` |

## VRVulkanTextureArrayData_t

| Field | Rust type | C type |
|---|---|---|
| `base` | `VRVulkanTextureData_t` | `VRVulkanTextureData_t` |
| `m_unArrayIndex` | `u32` | `uint32_t` |
| `m_unArraySize` | `u32` | `uint32_t` |

## D3D12TextureData_t

| Field | Rust type | C type |
|---|---|---|
| `m_pResource` | `*mut ID3D12Resource` | `struct ID3D12Resource *` |
| `m_pCommandQueue` | `*mut ID3D12CommandQueue` | `struct ID3D12CommandQueue *` |
| `m_nNodeMask` | `u32` | `uint32_t` |

## VREvent_Controller_t

| Field | Rust type | C type |
|---|---|---|
| `button` | `u32` | `uint32_t` |

## VREvent_Mouse_t

| Field | Rust type | C type |
|---|---|---|
| `x` | `f32` | `float` |
| `y` | `f32` | `float` |
| `button` | `u32` | `uint32_t` |
| `cursorIndex` | `u32` | `uint32_t` |

## VREvent_Scroll_t

| Field | Rust type | C type |
|---|---|---|
| `xdelta` | `f32` | `float` |
| `ydelta` | `f32` | `float` |
| `unused` | `u32` | `uint32_t` |
| `viewportscale` | `f32` | `float` |
| `cursorIndex` | `u32` | `uint32_t` |

## VREvent_TouchPadMove_t

| Field | Rust type | C type |
|---|---|---|
| `bFingerDown` | `bool` | `_Bool` |
| `flSecondsFingerDown` | `f32` | `float` |
| `fValueXFirst` | `f32` | `float` |
| `fValueYFirst` | `f32` | `float` |
| `fValueXRaw` | `f32` | `float` |
| `fValueYRaw` | `f32` | `float` |

## VREvent_Notification_t

| Field | Rust type | C type |
|---|---|---|
| `ulUserValue` | `u64` | `uint64_t` |
| `notificationId` | `u32` | `uint32_t` |

## VREvent_Process_t

| Field | Rust type | C type |
|---|---|---|
| `pid` | `u32` | `uint32_t` |
| `oldPid` | `u32` | `uint32_t` |
| `bForced` | `bool` | `_Bool` |
| `bConnectionLost` | `bool` | `_Bool` |

## VREvent_Overlay_t

| Field | Rust type | C type |
|---|---|---|
| `overlayHandle` | `u64` | `uint64_t` |
| `devicePath` | `u64` | `uint64_t` |
| `memoryBlockId` | `u64` | `uint64_t` |
| `cursorIndex` | `u32` | `uint32_t` |

## VREvent_Status_t

| Field | Rust type | C type |
|---|---|---|
| `statusState` | `u32` | `uint32_t` |

## VREvent_Keyboard_t

| Field | Rust type | C type |
|---|---|---|
| `cNewInput` | `[c_char; 8]` | `char [8]` |
| `uUserValue` | `u64` | `uint64_t` |
| `overlayHandle` | `u64` | `uint64_t` |

## VREvent_Ipd_t

| Field | Rust type | C type |
|---|---|---|
| `ipdMeters` | `f32` | `float` |

## VREvent_Chaperone_t

| Field | Rust type | C type |
|---|---|---|
| `m_nPreviousUniverse_deprecated` | `u64` | `uint64_t` |
| `m_nCurrentUniverse` | `u64` | `uint64_t` |

## VREvent_Reserved_t

| Field | Rust type | C type |
|---|---|---|
| `reserved0` | `u64` | `uint64_t` |
| `reserved1` | `u64` | `uint64_t` |
| `reserved2` | `u64` | `uint64_t` |
| `reserved3` | `u64` | `uint64_t` |
| `reserved4` | `u64` | `uint64_t` |
| `reserved5` | `u64` | `uint64_t` |

## VREvent_PerformanceTest_t

| Field | Rust type | C type |
|---|---|---|
| `m_nFidelityLevel` | `u32` | `uint32_t` |

## VREvent_SeatedZeroPoseReset_t

| Field | Rust type | C type |
|---|---|---|
| `bResetBySystemMenu` | `bool` | `_Bool` |

## VREvent_Screenshot_t

| Field | Rust type | C type |
|---|---|---|
| `handle` | `u32` | `uint32_t` |
| `type` | `u32` | `uint32_t` |

## VREvent_ScreenshotProgress_t

| Field | Rust type | C type |
|---|---|---|
| `progress` | `f32` | `float` |

## VREvent_ApplicationLaunch_t

| Field | Rust type | C type |
|---|---|---|
| `pid` | `u32` | `uint32_t` |
| `unArgsHandle` | `u32` | `uint32_t` |

## VREvent_EditingCameraSurface_t

| Field | Rust type | C type |
|---|---|---|
| `overlayHandle` | `u64` | `uint64_t` |
| `nVisualMode` | `u32` | `uint32_t` |

## VREvent_MessageOverlay_t

| Field | Rust type | C type |
|---|---|---|
| `unVRMessageOverlayResponse` | `u32` | `uint32_t` |

## VREvent_Property_t

| Field | Rust type | C type |
|---|---|---|
| `container` | `PropertyContainerHandle_t` | `PropertyContainerHandle_t` |
| `prop` | `ETrackedDeviceProperty` | `enum vr::ETrackedDeviceProperty` |

## VREvent_HapticVibration_t

| Field | Rust type | C type |
|---|---|---|
| `containerHandle` | `u64` | `uint64_t` |
| `componentHandle` | `u64` | `uint64_t` |
| `fDurationSeconds` | `f32` | `float` |
| `fFrequency` | `f32` | `float` |
| `fAmplitude` | `f32` | `float` |

## VREvent_WebConsole_t

| Field | Rust type | C type |
|---|---|---|
| `webConsoleHandle` | `WebConsoleHandle_t` | `WebConsoleHandle_t` |

## VREvent_InputBindingLoad_t

| Field | Rust type | C type |
|---|---|---|
| `ulAppContainer` | `PropertyContainerHandle_t` | `vr::PropertyContainerHandle_t` |
| `pathMessage` | `u64` | `uint64_t` |
| `pathUrl` | `u64` | `uint64_t` |
| `pathControllerType` | `u64` | `uint64_t` |

## VREvent_InputActionManifestLoad_t

| Field | Rust type | C type |
|---|---|---|
| `pathAppKey` | `u64` | `uint64_t` |
| `pathMessage` | `u64` | `uint64_t` |
| `pathMessageParam` | `u64` | `uint64_t` |
| `pathManifestPath` | `u64` | `uint64_t` |

## VREvent_SpatialAnchor_t

| Field | Rust type | C type |
|---|---|---|
| `unHandle` | `SpatialAnchorHandle_t` | `SpatialAnchorHandle_t` |

## VREvent_ProgressUpdate_t

| Field | Rust type | C type |
|---|---|---|
| `ulApplicationPropertyContainer` | `u64` | `uint64_t` |
| `pathDevice` | `u64` | `uint64_t` |
| `pathInputSource` | `u64` | `uint64_t` |
| `pathProgressAction` | `u64` | `uint64_t` |
| `pathIcon` | `u64` | `uint64_t` |
| `fProgress` | `f32` | `float` |

## VREvent_ShowUI_t

| Field | Rust type | C type |
|---|---|---|
| `eType` | `EShowUIType` | `enum vr::EShowUIType` |

## VREvent_ShowDevTools_t

| Field | Rust type | C type |
|---|---|---|
| `nBrowserIdentifier` | `i32` | `int32_t` |

## VREvent_HDCPError_t

| Field | Rust type | C type |
|---|---|---|
| `eCode` | `EHDCPError` | `enum vr::EHDCPError` |

## VREvent_AudioVolumeControl_t

| Field | Rust type | C type |
|---|---|---|
| `fVolumeLevel` | `f32` | `float` |

## VREvent_AudioMuteControl_t

| Field | Rust type | C type |
|---|---|---|
| `bMute` | `bool` | `_Bool` |

## VREvent_t

| Field | Rust type | C type |
|---|---|---|
| `eventType` | `u32` | `uint32_t` |
| `trackedDeviceIndex` | `TrackedDeviceIndex_t` | `TrackedDeviceIndex_t` |
| `eventAgeSeconds` | `f32` | `float` |
| `data` | `VREvent_Data_t` | `VREvent_Data_t` |

## RenderModel_ComponentState_t

| Field | Rust type | C type |
|---|---|---|
| `mTrackingToComponentRenderModel` | `HmdMatrix34_t` | `struct vr::HmdMatrix34_t` |
| `mTrackingToComponentLocal` | `HmdMatrix34_t` | `struct vr::HmdMatrix34_t` |
| `uProperties` | `VRComponentProperties` | `VRComponentProperties` |

## HiddenAreaMesh_t

| Field | Rust type | C type |
|---|---|---|
| `pVertexData` | `*const HmdVector2_t` | `const struct vr::HmdVector2_t *` |
| `unTriangleCount` | `u32` | `uint32_t` |

## VRControllerAxis_t

| Field | Rust type | C type |
|---|---|---|
| `x` | `f32` | `float` |
| `y` | `f32` | `float` |

## VRControllerState001_t

| Field | Rust type | C type |
|---|---|---|
| `unPacketNum` | `u32` | `uint32_t` |
| `ulButtonPressed` | `u64` | `uint64_t` |
| `ulButtonTouched` | `u64` | `uint64_t` |
| `rAxis` | `[VRControllerAxis_t; 5]` | `struct vr::VRControllerAxis_t [5]` |

## CameraVideoStreamFrameHeader_t

| Field | Rust type | C type |
|---|---|---|
| `eFrameType` | `EVRTrackedCameraFrameType` | `enum vr::EVRTrackedCameraFrameType` |
| `nWidth` | `u32` | `uint32_t` |
| `nHeight` | `u32` | `uint32_t` |
| `nBytesPerPixel` | `u32` | `uint32_t` |
| `nFrameSequence` | `u32` | `uint32_t` |
| `trackedDevicePose` | `TrackedDevicePose_t` | `struct vr::TrackedDevicePose_t` |
| `ulFrameExposureTime` | `u64` | `uint64_t` |

## Compositor_FrameTiming

| Field | Rust type | C type |
|---|---|---|
| `m_nSize` | `u32` | `uint32_t` |
| `m_nFrameIndex` | `u32` | `uint32_t` |
| `m_nNumFramePresents` | `u32` | `uint32_t` |
| `m_nNumMisPresented` | `u32` | `uint32_t` |
| `m_nNumDroppedFrames` | `u32` | `uint32_t` |
| `m_nReprojectionFlags` | `u32` | `uint32_t` |
| `m_flSystemTimeInSeconds` | `f64` | `double` |
| `m_flPreSubmitGpuMs` | `f32` | `float` |
| `m_flPostSubmitGpuMs` | `f32` | `float` |
| `m_flTotalRenderGpuMs` | `f32` | `float` |
| `m_flCompositorRenderGpuMs` | `f32` | `float` |
| `m_flCompositorRenderCpuMs` | `f32` | `float` |
| `m_flCompositorIdleCpuMs` | `f32` | `float` |
| `m_flClientFrameIntervalMs` | `f32` | `float` |
| `m_flPresentCallCpuMs` | `f32` | `float` |
| `m_flWaitForPresentCpuMs` | `f32` | `float` |
| `m_flSubmitFrameMs` | `f32` | `float` |
| `m_flWaitGetPosesCalledMs` | `f32` | `float` |
| `m_flNewPosesReadyMs` | `f32` | `float` |
| `m_flNewFrameReadyMs` | `f32` | `float` |
| `m_flCompositorUpdateStartMs` | `f32` | `float` |
| `m_flCompositorUpdateEndMs` | `f32` | `float` |
| `m_flCompositorRenderStartMs` | `f32` | `float` |
| `m_HmdPose` | `TrackedDevicePose_t` | `vr::TrackedDevicePose_t` |
| `m_nNumVSyncsReadyForUse` | `u32` | `uint32_t` |
| `m_nNumVSyncsToFirstView` | `u32` | `uint32_t` |
| `m_flTransferLatencyMs` | `f32` | `float` |

## Compositor_BenchmarkResults

| Field | Rust type | C type |
|---|---|---|
| `m_flMegaPixelsPerSecond` | `f32` | `float` |
| `m_flHmdRecommendedMegaPixelsPerSecond` | `f32` | `float` |

## DriverDirectMode_FrameTiming

| Field | Rust type | C type |
|---|---|---|
| `m_nSize` | `u32` | `uint32_t` |
| `m_nNumFramePresents` | `u32` | `uint32_t` |
| `m_nNumMisPresented` | `u32` | `uint32_t` |
| `m_nNumDroppedFrames` | `u32` | `uint32_t` |
| `m_nReprojectionFlags` | `u32` | `uint32_t` |

## ImuSample_t

| Field | Rust type | C type |
|---|---|---|
| `fSampleTime` | `f64` | `double` |
| `vAccel` | `HmdVector3d_t` | `struct vr::HmdVector3d_t` |
| `vGyro` | `HmdVector3d_t` | `struct vr::HmdVector3d_t` |
| `unOffScaleFlags` | `u32` | `uint32_t` |

## DistortionCoordinate_t

| Field | Rust type | C type |
|---|---|---|
| `u` | `f32` | `float` |
| `v` | `f32` | `float` |

## AppOverrideKeys_t

| Field | Rust type | C type |
|---|---|---|
| `pchKey` | `*const c_char` | `const char *` |
| `pchValue` | `*const c_char` | `const char *` |

## Compositor_CumulativeStats

| Field | Rust type | C type |
|---|---|---|
| `m_nPid` | `u32` | `uint32_t` |
| `m_nNumFramePresents` | `u32` | `uint32_t` |
| `m_nNumDroppedFrames` | `u32` | `uint32_t` |
| `m_nNumReprojectedFrames` | `u32` | `uint32_t` |
| `m_nNumFramePresentsOnStartup` | `u32` | `uint32_t` |
| `m_nNumDroppedFramesOnStartup` | `u32` | `uint32_t` |
| `m_nNumReprojectedFramesOnStartup` | `u32` | `uint32_t` |
| `m_nNumLoading` | `u32` | `uint32_t` |
| `m_nNumFramePresentsLoading` | `u32` | `uint32_t` |
| `m_nNumDroppedFramesLoading` | `u32` | `uint32_t` |
| `m_nNumReprojectedFramesLoading` | `u32` | `uint32_t` |
| `m_nNumTimedOut` | `u32` | `uint32_t` |
| `m_nNumFramePresentsTimedOut` | `u32` | `uint32_t` |
| `m_nNumDroppedFramesTimedOut` | `u32` | `uint32_t` |
| `m_nNumReprojectedFramesTimedOut` | `u32` | `uint32_t` |
| `m_nNumFrameSubmits` | `u32` | `uint32_t` |
| `m_flSumCompositorCPUTimeMS` | `vrshared_double` | `vrshared_double` |
| `m_flSumCompositorGPUTimeMS` | `vrshared_double` | `vrshared_double` |
| `m_flSumTargetFrameTimes` | `vrshared_double` | `vrshared_double` |
| `m_flSumApplicationCPUTimeMS` | `vrshared_double` | `vrshared_double` |
| `m_flSumApplicationGPUTimeMS` | `vrshared_double` | `vrshared_double` |
| `m_nNumFramesWithDepth` | `u32` | `uint32_t` |

## Compositor_StageRenderSettings

| Field | Rust type | C type |
|---|---|---|
| `m_PrimaryColor` | `HmdColor_t` | `struct vr::HmdColor_t` |
| `m_SecondaryColor` | `HmdColor_t` | `struct vr::HmdColor_t` |
| `m_flVignetteInnerRadius` | `f32` | `float` |
| `m_flVignetteOuterRadius` | `f32` | `float` |
| `m_flFresnelStrength` | `f32` | `float` |
| `m_bBackfaceCulling` | `bool` | `_Bool` |
| `m_bGreyscale` | `bool` | `_Bool` |
| `m_bWireframe` | `bool` | `_Bool` |

## VROverlayIntersectionParams_t

| Field | Rust type | C type |
|---|---|---|
| `vSource` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `vDirection` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `eOrigin` | `ETrackingUniverseOrigin` | `enum vr::ETrackingUniverseOrigin` |

## VROverlayIntersectionResults_t

| Field | Rust type | C type |
|---|---|---|
| `vPoint` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `vNormal` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `vUVs` | `HmdVector2_t` | `struct vr::HmdVector2_t` |
| `fDistance` | `f32` | `float` |

## IntersectionMaskRectangle_t

| Field | Rust type | C type |
|---|---|---|
| `m_flTopLeftX` | `f32` | `float` |
| `m_flTopLeftY` | `f32` | `float` |
| `m_flWidth` | `f32` | `float` |
| `m_flHeight` | `f32` | `float` |

## IntersectionMaskCircle_t

| Field | Rust type | C type |
|---|---|---|
| `m_flCenterX` | `f32` | `float` |
| `m_flCenterY` | `f32` | `float` |
| `m_flRadius` | `f32` | `float` |

## VROverlayIntersectionMaskPrimitive_t

| Field | Rust type | C type |
|---|---|---|
| `m_nPrimitiveType` | `EVROverlayIntersectionMaskPrimitiveType` | `enum vr::EVROverlayIntersectionMaskPrimitiveType` |
| `m_Primitive` | `VROverlayIntersectionMaskPrimitive_Data_t` | `VROverlayIntersectionMaskPrimitive_Data_t` |

## VROverlayProjection_t

| Field | Rust type | C type |
|---|---|---|
| `fLeft` | `f32` | `float` |
| `fRight` | `f32` | `float` |
| `fTop` | `f32` | `float` |
| `fBottom` | `f32` | `float` |

## VROverlayView_t

| Field | Rust type | C type |
|---|---|---|
| `overlayHandle` | `VROverlayHandle_t` | `VROverlayHandle_t` |
| `texture` | `Texture_t` | `struct vr::Texture_t` |
| `textureBounds` | `VRTextureBounds_t` | `struct vr::VRTextureBounds_t` |

## VRVulkanDevice_t

| Field | Rust type | C type |
|---|---|---|
| `m_pInstance` | `*mut VkInstance_T` | `struct VkInstance_T *` |
| `m_pDevice` | `*mut VkDevice_T` | `struct VkDevice_T *` |
| `m_pPhysicalDevice` | `*mut VkPhysicalDevice_T` | `struct VkPhysicalDevice_T *` |
| `m_pQueue` | `*mut VkQueue_T` | `struct VkQueue_T *` |
| `m_uQueueFamilyIndex` | `u32` | `uint32_t` |

## VRNativeDevice_t

| Field | Rust type | C type |
|---|---|---|
| `handle` | `*mut c_void` | `void *` |
| `eType` | `EDeviceType` | `enum vr::EDeviceType` |

## RenderModel_Vertex_t

| Field | Rust type | C type |
|---|---|---|
| `vPosition` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `vNormal` | `HmdVector3_t` | `struct vr::HmdVector3_t` |
| `rfTextureCoord` | `[f32; 2]` | `float [2]` |

## RenderModel_TextureMap_t

| Field | Rust type | C type |
|---|---|---|
| `unWidth` | `u16` | `uint16_t` |
| `unHeight` | `u16` | `uint16_t` |
| `rubTextureMapData` | `*const u8` | `const uint8_t *` |
| `format` | `EVRRenderModelTextureFormat` | `enum vr::EVRRenderModelTextureFormat` |
| `unMipLevels` | `u16` | `uint16_t` |

## RenderModel_t

| Field | Rust type | C type |
|---|---|---|
| `rVertexData` | `*const RenderModel_Vertex_t` | `const struct vr::RenderModel_Vertex_t *` |
| `unVertexCount` | `u32` | `uint32_t` |
| `rIndexData` | `*const u16` | `const uint16_t *` |
| `unTriangleCount` | `u32` | `uint32_t` |
| `diffuseTextureId` | `TextureID_t` | `TextureID_t` |

## RenderModel_ControllerMode_State_t

| Field | Rust type | C type |
|---|---|---|
| `bScrollWheelVisible` | `bool` | `_Bool` |

## NotificationBitmap_t

| Field | Rust type | C type |
|---|---|---|
| `m_pImageData` | `*mut c_void` | `void *` |
| `m_nWidth` | `i32` | `int32_t` |
| `m_nHeight` | `i32` | `int32_t` |
| `m_nBytesPerPixel` | `i32` | `int32_t` |

## CVRSettingHelper

| Field | Rust type | C type |
|---|---|---|
| `m_pSettings` | `*mut c_void` | `class vr::IVRSettings *` |

## InputAnalogActionData_t

| Field | Rust type | C type |
|---|---|---|
| `bActive` | `bool` | `_Bool` |
| `activeOrigin` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |
| `x` | `f32` | `float` |
| `y` | `f32` | `float` |
| `z` | `f32` | `float` |
| `deltaX` | `f32` | `float` |
| `deltaY` | `f32` | `float` |
| `deltaZ` | `f32` | `float` |
| `fUpdateTime` | `f32` | `float` |

## InputDigitalActionData_t

| Field | Rust type | C type |
|---|---|---|
| `bActive` | `bool` | `_Bool` |
| `activeOrigin` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |
| `bState` | `bool` | `_Bool` |
| `bChanged` | `bool` | `_Bool` |
| `fUpdateTime` | `f32` | `float` |

## InputPoseActionData_t

| Field | Rust type | C type |
|---|---|---|
| `bActive` | `bool` | `_Bool` |
| `activeOrigin` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |
| `pose` | `TrackedDevicePose_t` | `struct vr::TrackedDevicePose_t` |

## InputSkeletalActionData_t

| Field | Rust type | C type |
|---|---|---|
| `bActive` | `bool` | `_Bool` |
| `activeOrigin` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |

## InputOriginInfo_t

| Field | Rust type | C type |
|---|---|---|
| `devicePath` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |
| `trackedDeviceIndex` | `TrackedDeviceIndex_t` | `TrackedDeviceIndex_t` |
| `rchRenderModelComponentName` | `[c_char; 128]` | `char [128]` |

## InputBindingInfo_t

| Field | Rust type | C type |
|---|---|---|
| `rchDevicePathName` | `[c_char; 128]` | `char [128]` |
| `rchInputPathName` | `[c_char; 128]` | `char [128]` |
| `rchModeName` | `[c_char; 128]` | `char [128]` |
| `rchSlotName` | `[c_char; 128]` | `char [128]` |
| `rchInputSourceType` | `[c_char; 32]` | `char [32]` |

## VRActiveActionSet_t

| Field | Rust type | C type |
|---|---|---|
| `ulActionSet` | `VRActionSetHandle_t` | `VRActionSetHandle_t` |
| `ulRestrictedToDevice` | `VRInputValueHandle_t` | `VRInputValueHandle_t` |
| `ulSecondaryActionSet` | `VRActionSetHandle_t` | `VRActionSetHandle_t` |
| `unPadding` | `u32` | `uint32_t` |
| `nPriority` | `i32` | `int32_t` |

## VRSkeletalSummaryData_t

| Field | Rust type | C type |
|---|---|---|
| `flFingerCurl` | `[f32; 5]` | `float [5]` |
| `flFingerSplay` | `[f32; 4]` | `float [4]` |

## SpatialAnchorPose_t

| Field | Rust type | C type |
|---|---|---|
| `mAnchorToAbsoluteTracking` | `HmdMatrix34_t` | `struct vr::HmdMatrix34_t` |

## COpenVRContext

| Field | Rust type | C type |
|---|---|---|
| `m_pVRSystem` | `*mut c_void` | `class vr::IVRSystem *` |
| `m_pVRChaperone` | `*mut c_void` | `class vr::IVRChaperone *` |
| `m_pVRChaperoneSetup` | `*mut c_void` | `class vr::IVRChaperoneSetup *` |
| `m_pVRCompositor` | `*mut c_void` | `class vr::IVRCompositor *` |
| `m_pVRHeadsetView` | `*mut c_void` | `class vr::IVRHeadsetView *` |
| `m_pVROverlay` | `*mut c_void` | `class vr::IVROverlay *` |
| `m_pVROverlayView` | `*mut c_void` | `class vr::IVROverlayView *` |
| `m_pVRResources` | `*mut c_void` | `class vr::IVRResources *` |
| `m_pVRRenderModels` | `*mut c_void` | `class vr::IVRRenderModels *` |
| `m_pVRExtendedDisplay` | `*mut c_void` | `class vr::IVRExtendedDisplay *` |
| `m_pVRSettings` | `*mut c_void` | `class vr::IVRSettings *` |
| `m_pVRApplications` | `*mut c_void` | `class vr::IVRApplications *` |
| `m_pVRTrackedCamera` | `*mut c_void` | `class vr::IVRTrackedCamera *` |
| `m_pVRScreenshots` | `*mut c_void` | `class vr::IVRScreenshots *` |
| `m_pVRDriverManager` | `*mut c_void` | `class vr::IVRDriverManager *` |
| `m_pVRInput` | `*mut c_void` | `class vr::IVRInput *` |
| `m_pVRIOBuffer` | `*mut c_void` | `class vr::IVRIOBuffer *` |
| `m_pVRSpatialAnchors` | `*mut c_void` | `class vr::IVRSpatialAnchors *` |
| `m_pVRDebug` | `*mut c_void` | `class vr::IVRDebug *` |
| `m_pVRNotifications` | `*mut c_void` | `class vr::IVRNotifications *` |
| `m_pVRIPCResourceManagerClient` | `*mut c_void` | `class vr::IVRIPCResourceManagerClient *` |

## PropertyWrite_t

| Field | Rust type | C type |
|---|---|---|
| `prop` | `ETrackedDeviceProperty` | `enum vr::ETrackedDeviceProperty` |
| `writeType` | `EPropertyWriteType` | `enum vr::EPropertyWriteType` |
| `eSetError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |
| `pvBuffer` | `*mut c_void` | `void *` |
| `unBufferSize` | `u32` | `uint32_t` |
| `unTag` | `PropertyTypeTag_t` | `PropertyTypeTag_t` |
| `eError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |

## PropertyRead_t

| Field | Rust type | C type |
|---|---|---|
| `prop` | `ETrackedDeviceProperty` | `enum vr::ETrackedDeviceProperty` |
| `pvBuffer` | `*mut c_void` | `void *` |
| `unBufferSize` | `u32` | `uint32_t` |
| `unTag` | `PropertyTypeTag_t` | `PropertyTypeTag_t` |
| `unRequiredBufferSize` | `u32` | `uint32_t` |
| `eError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |

## CVRPropertyHelpers

| Field | Rust type | C type |
|---|---|---|
| `m_pProperties` | `*mut c_void` | `class vr::IVRProperties *` |

## PathWriteOptions_t

| Field | Rust type | C type |
|---|---|---|
| `bPostEvents` | `bool` | `_Bool` |

## PathWrite_t

| Field | Rust type | C type |
|---|---|---|
| `ulPath` | `PathHandle_t` | `PathHandle_t` |
| `writeType` | `EPropertyWriteType` | `enum vr::EPropertyWriteType` |
| `eSetError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |
| `pvBuffer` | `*mut c_void` | `void *` |
| `unBufferSize` | `u32` | `uint32_t` |
| `unTag` | `PropertyTypeTag_t` | `PropertyTypeTag_t` |
| `eError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |
| `pszPath` | `*const c_char` | `const char *` |
| `bPostEvents` | `bool` | `_Bool` |
| `bValueChanged` | `bool` | `_Bool` |

## PathRead_t

| Field | Rust type | C type |
|---|---|---|
| `ulPath` | `PathHandle_t` | `PathHandle_t` |
| `pvBuffer` | `*mut c_void` | `void *` |
| `unBufferSize` | `u32` | `uint32_t` |
| `unTag` | `PropertyTypeTag_t` | `PropertyTypeTag_t` |
| `unRequiredBufferSize` | `u32` | `uint32_t` |
| `eError` | `ETrackedPropertyError` | `enum vr::ETrackedPropertyError` |
| `pszPath` | `*const c_char` | `const char *` |

## VREvent_Data_t

| Field | Rust type | C type |
|---|---|---|
| `reserved` | `VREvent_Reserved_t` | `VREvent_Reserved_t` |
| `controller` | `VREvent_Controller_t` | `VREvent_Controller_t` |
| `mouse` | `VREvent_Mouse_t` | `VREvent_Mouse_t` |
| `scroll` | `VREvent_Scroll_t` | `VREvent_Scroll_t` |
| `process` | `VREvent_Process_t` | `VREvent_Process_t` |
| `notification` | `VREvent_Notification_t` | `VREvent_Notification_t` |
| `overlay` | `VREvent_Overlay_t` | `VREvent_Overlay_t` |
| `status` | `VREvent_Status_t` | `VREvent_Status_t` |
| `keyboard` | `VREvent_Keyboard_t` | `VREvent_Keyboard_t` |
| `ipd` | `VREvent_Ipd_t` | `VREvent_Ipd_t` |
| `chaperone` | `VREvent_Chaperone_t` | `VREvent_Chaperone_t` |
| `performanceTest` | `VREvent_PerformanceTest_t` | `VREvent_PerformanceTest_t` |
| `touchPadMove` | `VREvent_TouchPadMove_t` | `VREvent_TouchPadMove_t` |
| `seatedZeroPoseReset` | `VREvent_SeatedZeroPoseReset_t` | `VREvent_SeatedZeroPoseReset_t` |
| `screenshot` | `VREvent_Screenshot_t` | `VREvent_Screenshot_t` |
| `screenshotProgress` | `VREvent_ScreenshotProgress_t` | `VREvent_ScreenshotProgress_t` |
| `applicationLaunch` | `VREvent_ApplicationLaunch_t` | `VREvent_ApplicationLaunch_t` |
| `cameraSurface` | `VREvent_EditingCameraSurface_t` | `VREvent_EditingCameraSurface_t` |
| `messageOverlay` | `VREvent_MessageOverlay_t` | `VREvent_MessageOverlay_t` |
| `property` | `VREvent_Property_t` | `VREvent_Property_t` |
| `hapticVibration` | `VREvent_HapticVibration_t` | `VREvent_HapticVibration_t` |
| `webConsole` | `VREvent_WebConsole_t` | `VREvent_WebConsole_t` |
| `inputBinding` | `VREvent_InputBindingLoad_t` | `VREvent_InputBindingLoad_t` |
| `actionManifest` | `VREvent_InputActionManifestLoad_t` | `VREvent_InputActionManifestLoad_t` |
| `spatialAnchor` | `VREvent_SpatialAnchor_t` | `VREvent_SpatialAnchor_t` |
| `progressUpdate` | `VREvent_ProgressUpdate_t` | `VREvent_ProgressUpdate_t` |
| `showUi` | `VREvent_ShowUI_t` | `VREvent_ShowUI_t` |
| `showDevTools` | `VREvent_ShowDevTools_t` | `VREvent_ShowDevTools_t` |
| `hdcpError` | `VREvent_HDCPError_t` | `VREvent_HDCPError_t` |
| `audioVolumeControl` | `VREvent_AudioVolumeControl_t` | `VREvent_AudioVolumeControl_t` |
| `audioMuteControl` | `VREvent_AudioMuteControl_t` | `VREvent_AudioMuteControl_t` |

## VROverlayIntersectionMaskPrimitive_Data_t

| Field | Rust type | C type |
|---|---|---|
| `m_Rectangle` | `IntersectionMaskRectangle_t` | `IntersectionMaskRectangle_t` |
| `m_Circle` | `IntersectionMaskCircle_t` | `IntersectionMaskCircle_t` |

