# Input (`IVRInput_011`)

Rust: `rsvr_openvr::Input`, from `ctx.input()`. Raw table: `sys::IVRInput_FnTable`.

## `SetActionManifestPath`

```rust
fn set_action_manifest_path(&self, action_manifest_path: &str) -> Result<()>
```

C++: `vr::EVRInputError SetActionManifestPath(const char * pchActionManifestPath)`

Valve:

```text
Sets the path to the action manifest JSON file that is used by this application. If this information
was set on the Steam partner site, calls to this function are ignored. If the Steam partner site
setting and the path provided by this call are different, VRInputError_MismatchedActionManifest is returned.
This call must be made before the first call to UpdateActionState or IVRSystem::PollNextEvent.
```

## `GetActionSetHandle`

```rust
fn get_action_set_handle(&self, action_set_name: &str) -> Result<VRActionSetHandle_t>
```

C++: `vr::EVRInputError GetActionSetHandle(const char * pchActionSetName, vr::VRActionSetHandle_t * pHandle)`

Valve:

```text
Returns a handle for an action set. This handle is used for all performance-sensitive calls.
```

## `GetActionHandle`

```rust
fn get_action_handle(&self, action_name: &str) -> Result<VRActionHandle_t>
```

C++: `vr::EVRInputError GetActionHandle(const char * pchActionName, vr::VRActionHandle_t * pHandle)`

Valve:

```text
Returns a handle for an action. This handle is used for all performance-sensitive calls.
```

## `GetInputSourceHandle`

```rust
fn get_input_source_handle(&self, input_source_path: &str) -> Result<VRInputValueHandle_t>
```

C++: `vr::EVRInputError GetInputSourceHandle(const char * pchInputSourcePath, vr::VRInputValueHandle_t * pHandle)`

Valve:

```text
Returns a handle for any path in the input system. E.g. /user/hand/right
```

## `UpdateActionState`

```rust
fn update_action_state(&self, sets: &[VRActiveActionSet_t]) -> Result<()>
```

C++: `vr::EVRInputError UpdateActionState(struct vr::VRActiveActionSet_t * pSets, uint32_t unSizeOfVRSelectedActionSet_t, uint32_t unSetCount)`

Valve:

```text
Reads the current state into all actions. After this call, the results of Get*Action calls
will be the same until the next call to UpdateActionState.
```

## `GetDigitalActionData`

```rust
fn get_digital_action_data(&self, action: VRActionHandle_t, restrict_to_device: VRInputValueHandle_t) -> Result<InputDigitalActionData_t>
```

C++: `vr::EVRInputError GetDigitalActionData(vr::VRActionHandle_t action, struct vr::InputDigitalActionData_t * pActionData, uint32_t unActionDataSize, vr::VRInputValueHandle_t ulRestrictToDevice)`

Valve:

```text
Reads the state of a digital action given its handle. This will return VRInputError_WrongType if the type of
action is something other than digital
```

## `GetAnalogActionData`

```rust
fn get_analog_action_data(&self, action: VRActionHandle_t, restrict_to_device: VRInputValueHandle_t) -> Result<InputAnalogActionData_t>
```

C++: `vr::EVRInputError GetAnalogActionData(vr::VRActionHandle_t action, struct vr::InputAnalogActionData_t * pActionData, uint32_t unActionDataSize, vr::VRInputValueHandle_t ulRestrictToDevice)`

Valve:

```text
Reads the state of an analog action given its handle. This will return VRInputError_WrongType if the type of
action is something other than analog
```

## `GetPoseActionDataRelativeToNow`

```rust
fn get_pose_action_data_relative_to_now(&self, action: VRActionHandle_t, origin: ETrackingUniverseOrigin, predicted_seconds_from_now: f32, restrict_to_device: VRInputValueHandle_t) -> Result<InputPoseActionData_t>
```

C++: `vr::EVRInputError GetPoseActionDataRelativeToNow(vr::VRActionHandle_t action, vr::ETrackingUniverseOrigin eOrigin, float fPredictedSecondsFromNow, struct vr::InputPoseActionData_t * pActionData, uint32_t unActionDataSize, vr::VRInputValueHandle_t ulRestrictToDevice)`

Valve:

```text
Reads the state of a pose action given its handle for the number of seconds relative to now. This
will generally be called with negative times from the fUpdateTime fields in other actions.
```

## `GetPoseActionDataForNextFrame`

```rust
fn get_pose_action_data_for_next_frame(&self, action: VRActionHandle_t, origin: ETrackingUniverseOrigin, restrict_to_device: VRInputValueHandle_t) -> Result<InputPoseActionData_t>
```

C++: `vr::EVRInputError GetPoseActionDataForNextFrame(vr::VRActionHandle_t action, vr::ETrackingUniverseOrigin eOrigin, struct vr::InputPoseActionData_t * pActionData, uint32_t unActionDataSize, vr::VRInputValueHandle_t ulRestrictToDevice)`

Valve:

```text
Reads the state of a pose action given its handle. The returned values will match the values returned
by the last call to IVRCompositor::WaitGetPoses().
```

## `GetSkeletalActionData`

```rust
fn get_skeletal_action_data(&self, action: VRActionHandle_t) -> Result<InputSkeletalActionData_t>
```

C++: `vr::EVRInputError GetSkeletalActionData(vr::VRActionHandle_t action, struct vr::InputSkeletalActionData_t * pActionData, uint32_t unActionDataSize)`

Valve:

```text
Reads the state of a skeletal action given its handle.
```

## `GetDominantHand`

```rust
fn get_dominant_hand(&self) -> Result<ETrackedControllerRole>
```

C++: `vr::EVRInputError GetDominantHand(vr::ETrackedControllerRole * peDominantHand)`

Valve:

```text
Returns the current dominant hand for the user for this application. This function will only return success for applications
which include "supports_dominant_hand_setting": true in their action manifests. The dominant hand will only change after
a call to UpdateActionState, and the action data returned after that point will use the new dominant hand.
```

## `SetDominantHand`

```rust
fn set_dominant_hand(&self, dominant_hand: ETrackedControllerRole) -> Result<()>
```

C++: `vr::EVRInputError SetDominantHand(vr::ETrackedControllerRole eDominantHand)`

Valve:

```text
Sets the dominant hand for the user for this application.
```

## `GetEyeTrackingDataRelativeToNow`

```rust
fn get_eye_tracking_data_relative_to_now(&self, action: VRActionHandle_t, origin: ETrackingUniverseOrigin, predicted_seconds_from_now: f32) -> Result<VREyeTrackingData_t>
```

C++: `vr::EVRInputError GetEyeTrackingDataRelativeToNow(vr::VRActionHandle_t action, vr::ETrackingUniverseOrigin eOrigin, float fPredictedSecondsFromNow, vr::VREyeTrackingData_t * pEyeTrackingData, uint32_t ulEyeTrackingDataSize)`

Valve:

```text
Reads the state of an eye tracking action given its handle for the number of seconds relative to now.
This will generally be called with negative times from the fUpdateTime fields in other actions.
```

## `GetEyeTrackingDataForNextFrame`

```rust
fn get_eye_tracking_data_for_next_frame(&self, action: VRActionHandle_t, origin: ETrackingUniverseOrigin) -> Result<VREyeTrackingData_t>
```

C++: `vr::EVRInputError GetEyeTrackingDataForNextFrame(vr::VRActionHandle_t action, vr::ETrackingUniverseOrigin eOrigin, vr::VREyeTrackingData_t * pEyeTrackingData, uint32_t ulEyeTrackingDataSize)`

Valve:

```text
Reads the state of an eye tracking action given its handle. The returned data will be for the frame
predicted by last call to IVRCompositor::WaitGetPoses().
```

## `GetBoneCount`

```rust
fn get_bone_count(&self, action: VRActionHandle_t) -> Result<u32>
```

C++: `vr::EVRInputError GetBoneCount(vr::VRActionHandle_t action, uint32_t * pBoneCount)`

Valve:

```text
Reads the number of bones in skeleton associated with the given action
```

## `GetBoneHierarchy`

```rust
fn get_bone_hierarchy(&self, action: VRActionHandle_t, parent_indices: &mut [BoneIndex_t]) -> Result<()>
```

C++: `vr::EVRInputError GetBoneHierarchy(vr::VRActionHandle_t action, vr::BoneIndex_t * pParentIndices, uint32_t unIndexArayCount)`

Valve:

```text
Fills the given array with the index of each bone's parent in the skeleton associated with the given action
```

## `GetBoneName`

```rust
fn get_bone_name(&self, action: VRActionHandle_t, bone_index: BoneIndex_t) -> Result<String>
```

C++: `vr::EVRInputError GetBoneName(vr::VRActionHandle_t action, vr::BoneIndex_t nBoneIndex, char * pchBoneName, uint32_t unNameBufferSize)`

Valve:

```text
Fills the given buffer with the name of the bone at the given index in the skeleton associated with the given action
```

## `GetSkeletalReferenceTransforms`

```rust
fn get_skeletal_reference_transforms(&self, action: VRActionHandle_t, transform_space: EVRSkeletalTransformSpace, reference_pose: EVRSkeletalReferencePose, transform_array: &mut [VRBoneTransform_t]) -> Result<()>
```

C++: `vr::EVRInputError GetSkeletalReferenceTransforms(vr::VRActionHandle_t action, vr::EVRSkeletalTransformSpace eTransformSpace, vr::EVRSkeletalReferencePose eReferencePose, struct vr::VRBoneTransform_t * pTransformArray, uint32_t unTransformArrayCount)`

Valve:

```text
Fills the given buffer with the transforms for a specific static skeletal reference pose
```

## `GetSkeletalTrackingLevel`

```rust
fn get_skeletal_tracking_level(&self, action: VRActionHandle_t) -> Result<EVRSkeletalTrackingLevel>
```

C++: `vr::EVRInputError GetSkeletalTrackingLevel(vr::VRActionHandle_t action, vr::EVRSkeletalTrackingLevel * pSkeletalTrackingLevel)`

Valve:

```text
Reads the level of accuracy to which the controller is able to track the user to recreate a skeletal pose
```

## `GetSkeletalBoneData`

```rust
fn get_skeletal_bone_data(&self, action: VRActionHandle_t, transform_space: EVRSkeletalTransformSpace, motion_range: EVRSkeletalMotionRange, transform_array: &mut [VRBoneTransform_t]) -> Result<()>
```

C++: `vr::EVRInputError GetSkeletalBoneData(vr::VRActionHandle_t action, vr::EVRSkeletalTransformSpace eTransformSpace, vr::EVRSkeletalMotionRange eMotionRange, struct vr::VRBoneTransform_t * pTransformArray, uint32_t unTransformArrayCount)`

Valve:

```text
Reads the state of the skeletal bone data associated with this action and copies it into the given buffer.
```

## `GetSkeletalSummaryData`

```rust
fn get_skeletal_summary_data(&self, action: VRActionHandle_t, summary_type: EVRSummaryType) -> Result<VRSkeletalSummaryData_t>
```

C++: `vr::EVRInputError GetSkeletalSummaryData(vr::VRActionHandle_t action, vr::EVRSummaryType eSummaryType, struct vr::VRSkeletalSummaryData_t * pSkeletalSummaryData)`

Valve:

```text
Reads summary information about the current pose of the skeleton associated with the given action.
```

## `GetSkeletalBoneDataCompressed`

```rust
unsafe fn get_skeletal_bone_data_compressed(&self, action: VRActionHandle_t, motion_range: EVRSkeletalMotionRange, compressed_data: *mut c_void, compressed_size: u32) -> Result<u32>
```

C++: `vr::EVRInputError GetSkeletalBoneDataCompressed(vr::VRActionHandle_t action, vr::EVRSkeletalMotionRange eMotionRange, void * pvCompressedData, uint32_t unCompressedSize, uint32_t * punRequiredCompressedSize)`

Valve:

```text
Reads the state of the skeletal bone data in a compressed form that is suitable for
sending over the network. The required buffer size will never exceed ( sizeof(VR_BoneTransform_t)*boneCount + 2).
Usually the size will be much smaller.
```

## `DecompressSkeletalBoneData`

```rust
unsafe fn decompress_skeletal_bone_data(&self, compressed_buffer: *const c_void, compressed_buffer_size: u32, transform_space: EVRSkeletalTransformSpace, transform_array: &mut [VRBoneTransform_t]) -> Result<()>
```

C++: `vr::EVRInputError DecompressSkeletalBoneData(const void * pvCompressedBuffer, uint32_t unCompressedBufferSize, vr::EVRSkeletalTransformSpace eTransformSpace, struct vr::VRBoneTransform_t * pTransformArray, uint32_t unTransformArrayCount)`

Valve:

```text
Turns a compressed buffer from GetSkeletalBoneDataCompressed and turns it back into a bone transform array.
```

## `TriggerHapticVibrationAction`

```rust
fn trigger_haptic_vibration_action(&self, action: VRActionHandle_t, start_seconds_from_now: f32, duration_seconds: f32, frequency: f32, amplitude: f32, restrict_to_device: VRInputValueHandle_t) -> Result<()>
```

C++: `vr::EVRInputError TriggerHapticVibrationAction(vr::VRActionHandle_t action, float fStartSecondsFromNow, float fDurationSeconds, float fFrequency, float fAmplitude, vr::VRInputValueHandle_t ulRestrictToDevice)`

Valve:

```text
Triggers a haptic event as described by the specified action
```

## `GetActionOrigins`

```rust
fn get_action_origins(&self, action_set_handle: VRActionSetHandle_t, digital_action_handle: VRActionHandle_t, origins_out: &mut [VRInputValueHandle_t]) -> Result<()>
```

C++: `vr::EVRInputError GetActionOrigins(vr::VRActionSetHandle_t actionSetHandle, vr::VRActionHandle_t digitalActionHandle, vr::VRInputValueHandle_t * originsOut, uint32_t originOutCount)`

Valve:

```text
Retrieve origin handles for an action
```

## `GetOriginLocalizedName`

```rust
fn get_origin_localized_name(&self, origin: VRInputValueHandle_t, string_sections_to_include: i32) -> Result<String>
```

C++: `vr::EVRInputError GetOriginLocalizedName(vr::VRInputValueHandle_t origin, char * pchNameArray, uint32_t unNameArraySize, int32_t unStringSectionsToInclude)`

Valve:

```text
Retrieves the name of the origin in the current language. unStringSectionsToInclude is a bitfield of values in EVRInputStringBits that allows the
application to specify which parts of the origin's information it wants a string for.
```

## `GetOriginTrackedDeviceInfo`

```rust
fn get_origin_tracked_device_info(&self, origin: VRInputValueHandle_t) -> Result<InputOriginInfo_t>
```

C++: `vr::EVRInputError GetOriginTrackedDeviceInfo(vr::VRInputValueHandle_t origin, struct vr::InputOriginInfo_t * pOriginInfo, uint32_t unOriginInfoSize)`

Valve:

```text
Retrieves useful information for the origin of this action
```

## `GetActionBindingInfo`

```rust
fn get_action_binding_info(&self, action: VRActionHandle_t, origin_info: &mut [InputBindingInfo_t]) -> Result<u32>
```

C++: `vr::EVRInputError GetActionBindingInfo(vr::VRActionHandle_t action, struct vr::InputBindingInfo_t * pOriginInfo, uint32_t unBindingInfoSize, uint32_t unBindingInfoCount, uint32_t * punReturnedBindingInfoCount)`

Valve:

```text
Retrieves useful information about the bindings for an action
```

## `ShowActionOrigins`

```rust
fn show_action_origins(&self, action_set_handle: VRActionSetHandle_t, action_handle: VRActionHandle_t) -> Result<()>
```

C++: `vr::EVRInputError ShowActionOrigins(vr::VRActionSetHandle_t actionSetHandle, vr::VRActionHandle_t ulActionHandle)`

Valve:

```text
Shows the current binding for the action in-headset
```

## `ShowBindingsForActionSet`

```rust
fn show_bindings_for_action_set(&self, sets: &[VRActiveActionSet_t], origin_to_highlight: VRInputValueHandle_t) -> Result<()>
```

C++: `vr::EVRInputError ShowBindingsForActionSet(struct vr::VRActiveActionSet_t * pSets, uint32_t unSizeOfVRSelectedActionSet_t, uint32_t unSetCount, vr::VRInputValueHandle_t originToHighlight)`

Valve:

```text
Shows the current binding all the actions in the specified action sets
```

## `GetComponentStateForBinding`

```rust
fn get_component_state_for_binding(&self, render_model_name: &str, component_name: &str, origin_info: &InputBindingInfo_t, binding_info_count: u32) -> Result<RenderModel_ComponentState_t>
```

C++: `vr::EVRInputError GetComponentStateForBinding(const char * pchRenderModelName, const char * pchComponentName, const struct vr::InputBindingInfo_t * pOriginInfo, uint32_t unBindingInfoSize, uint32_t unBindingInfoCount, vr::RenderModel_ComponentState_t * pComponentState)`

Valve:

```text
Use this to query what action on the component returned by GetOriginTrackedDeviceInfo would trigger this binding.
```

## `IsUsingLegacyInput`

```rust
fn is_using_legacy_input(&self) -> Result<bool>
```

C++: `bool IsUsingLegacyInput()`

Valve:

```text
--------------- Legacy Input ------------------- //
```

## `OpenBindingUI`

```rust
fn open_binding_ui(&self, app_key: Option<&str>, action_set_handle: VRActionSetHandle_t, device_handle: VRInputValueHandle_t, show_on_desktop: bool) -> Result<()>
```

C++: `vr::EVRInputError OpenBindingUI(const char * pchAppKey, vr::VRActionSetHandle_t ulActionSetHandle, vr::VRInputValueHandle_t ulDeviceHandle, bool bShowOnDesktop)`

`app_key`: `None` passes NULL.

Valve:

```text
Opens the binding user interface. If no app key is provided it will use the key from the calling process.
If no set is provided it will open to the root of the app binding page.
```

## `GetBindingVariant`

```rust
fn get_binding_variant(&self, device_path: VRInputValueHandle_t) -> Result<String>
```

C++: `vr::EVRInputError GetBindingVariant(vr::VRInputValueHandle_t ulDevicePath, char * pchVariantArray, uint32_t unVariantArraySize)`

Valve:

```text
Returns the variant set in the current bindings. If the binding doesn't include a variant setting, this function
will return an empty string
```

