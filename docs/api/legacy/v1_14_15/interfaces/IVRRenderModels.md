# RenderModels (`IVRRenderModels_006`)

Rust: `rsvr_openvr::legacy::v1_14_15::RenderModels`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::RenderModels>()`. Raw table: `sys::legacy::v1_14_15::IVRRenderModels_FnTable`.

## `LoadRenderModel_Async`

```rust
unsafe fn load_render_model_async(&self, render_model_name: &str, render_model: *mut *mut RenderModel_t) -> Result<()>
```

C++: `vr::EVRRenderModelError LoadRenderModel_Async(const char * pchRenderModelName, struct vr::RenderModel_t ** ppRenderModel)`

Valve:

```text
Loads and returns a render model for use in the application. pchRenderModelName should be a render model name
from the Prop_RenderModelName_String property or an absolute path name to a render model on disk.
The resulting render model is valid until VR_Shutdown() is called or until FreeRenderModel() is called. When the
application is finished with the render model it should call FreeRenderModel() to free the memory associated
with the model.
The method returns VRRenderModelError_Loading while the render model is still being loaded.
The method returns VRRenderModelError_None once loaded successfully, otherwise will return an error.
```

## `FreeRenderModel`

```rust
fn free_render_model(&self) -> Result<RenderModel_t>
```

C++: `void FreeRenderModel(struct vr::RenderModel_t * pRenderModel)`

Valve:

```text
Frees a previously returned render model
It is safe to call this on a null ptr.
```

## `LoadTexture_Async`

```rust
unsafe fn load_texture_async(&self, texture_id: TextureID_t, texture: *mut *mut RenderModel_TextureMap_t) -> Result<()>
```

C++: `vr::EVRRenderModelError LoadTexture_Async(vr::TextureID_t textureId, struct vr::RenderModel_TextureMap_t ** ppTexture)`

Valve:

```text
Loads and returns a texture for use in the application.
```

## `FreeTexture`

```rust
fn free_texture(&self) -> Result<RenderModel_TextureMap_t>
```

C++: `void FreeTexture(struct vr::RenderModel_TextureMap_t * pTexture)`

Valve:

```text
Frees a previously returned texture
It is safe to call this on a null ptr.
```

## `LoadTextureD3D11_Async`

```rust
unsafe fn load_texture_d3_d11_async(&self, texture_id: TextureID_t, d3_d11_device: *mut c_void, d3_d11_texture2_d: *mut *mut c_void) -> Result<()>
```

C++: `vr::EVRRenderModelError LoadTextureD3D11_Async(vr::TextureID_t textureId, void * pD3D11Device, void ** ppD3D11Texture2D)`

Valve:

```text
Creates a D3D11 texture and loads data into it.
```

## `LoadIntoTextureD3D11_Async`

```rust
unsafe fn load_into_texture_d3_d11_async(&self, texture_id: TextureID_t, dst_texture: *mut c_void) -> Result<()>
```

C++: `vr::EVRRenderModelError LoadIntoTextureD3D11_Async(vr::TextureID_t textureId, void * pDstTexture)`

Valve:

```text
Helper function to copy the bits into an existing texture.
```

## `FreeTextureD3D11`

```rust
unsafe fn free_texture_d3_d11(&self, d3_d11_texture2_d: *mut c_void) -> Result<()>
```

C++: `void FreeTextureD3D11(void * pD3D11Texture2D)`

Valve:

```text
Use this to free textures created with LoadTextureD3D11_Async instead of calling Release on them.
```

## `GetRenderModelName`

```rust
fn get_render_model_name(&self, render_model_index: u32) -> Result<String>
```

C++: `uint32_t GetRenderModelName(uint32_t unRenderModelIndex, char * pchRenderModelName, uint32_t unRenderModelNameLen)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Use this to get the names of available render models.  Index does not correlate to a tracked device index, but
is only used for iterating over all available render models.  If the index is out of range, this function will return 0.
Otherwise, it will return the size of the buffer required for the name.
```

## `GetRenderModelCount`

```rust
fn get_render_model_count(&self) -> Result<u32>
```

C++: `uint32_t GetRenderModelCount()`

Valve:

```text
Returns the number of available render models.
```

## `GetComponentCount`

```rust
fn get_component_count(&self, render_model_name: &str) -> Result<u32>
```

C++: `uint32_t GetComponentCount(const char * pchRenderModelName)`

Valve:

```text
Returns the number of components of the specified render model.
Components are useful when client application wish to draw, label, or otherwise interact with components of tracked objects.
Examples controller components:
renderable things such as triggers, buttons
non-renderable things which include coordinate systems such as 'tip', 'base', a neutral controller agnostic hand-pose
If all controller components are enumerated and rendered, it will be equivalent to drawing the traditional render model
Returns 0 if components not supported, >0 otherwise
```

## `GetComponentName`

```rust
fn get_component_name(&self, render_model_name: &str, component_index: u32) -> Result<String>
```

C++: `uint32_t GetComponentName(const char * pchRenderModelName, uint32_t unComponentIndex, char * pchComponentName, uint32_t unComponentNameLen)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Use this to get the names of available components.  Index does not correlate to a tracked device index, but
is only used for iterating over all available components.  If the index is out of range, this function will return 0.
Otherwise, it will return the size of the buffer required for the name.
```

## `GetComponentButtonMask`

```rust
fn get_component_button_mask(&self, render_model_name: &str, component_name: &str) -> Result<u64>
```

C++: `uint64_t GetComponentButtonMask(const char * pchRenderModelName, const char * pchComponentName)`

Valve:

```text
Get the button mask for all buttons associated with this component
If no buttons (or axes) are associated with this component, return 0
Note: multiple components may be associated with the same button. Ex: two grip buttons on a single controller.
Note: A single component may be associated with multiple buttons. Ex: A trackpad which also provides "D-pad" functionality
```

## `GetComponentRenderModelName`

```rust
fn get_component_render_model_name(&self, render_model_name: &str, component_name: &str) -> Result<String>
```

C++: `uint32_t GetComponentRenderModelName(const char * pchRenderModelName, const char * pchComponentName, char * pchComponentRenderModelName, uint32_t unComponentRenderModelNameLen)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Use this to get the render model name for the specified rendermode/component combination, to be passed to LoadRenderModel.
If the component name is out of range, this function will return 0.
Otherwise, it will return the size of the buffer required for the name.
```

## `GetComponentStateForDevicePath`

```rust
fn get_component_state_for_device_path(&self, render_model_name: &str, component_name: &str, device_path: VRInputValueHandle_t, state: &RenderModel_ControllerMode_State_t) -> Result<Option<RenderModel_ComponentState_t>>
```

C++: `bool GetComponentStateForDevicePath(const char * pchRenderModelName, const char * pchComponentName, vr::VRInputValueHandle_t devicePath, const vr::RenderModel_ControllerMode_State_t * pState, vr::RenderModel_ComponentState_t * pComponentState)`

Returns `None` when the call returns `false`.

Valve:

```text
Use this to query information about the component, as a function of the controller state.
For dynamic controller components (ex: trigger) values will reflect component motions
For static components this will return a consistent value independent of the VRControllerState_t
If the pchRenderModelName or pchComponentName is invalid, this will return false (and transforms will be set to identity).
Otherwise, return true
Note: For dynamic objects, visibility may be dynamic. (I.e., true/false will be returned based on controller state and controller mode state )
```

## `GetComponentState`

```rust
fn get_component_state(&self, render_model_name: &str, component_name: &str, controller_state: &VRControllerState_t, state: &RenderModel_ControllerMode_State_t) -> Result<Option<RenderModel_ComponentState_t>>
```

C++: `bool GetComponentState(const char * pchRenderModelName, const char * pchComponentName, const vr::VRControllerState_t * pControllerState, const struct vr::RenderModel_ControllerMode_State_t * pState, struct vr::RenderModel_ComponentState_t * pComponentState)`

Returns `None` when the call returns `false`.

Valve:

```text
This version of GetComponentState takes a controller state block instead of an action origin. This function is deprecated. You should use the new input system and GetComponentStateForDevicePath instead.
```

## `RenderModelHasComponent`

```rust
fn render_model_has_component(&self, render_model_name: &str, component_name: &str) -> Result<bool>
```

C++: `bool RenderModelHasComponent(const char * pchRenderModelName, const char * pchComponentName)`

Valve:

```text
Returns true if the render model has a component with the specified name
```

## `GetRenderModelThumbnailURL`

```rust
fn get_render_model_thumbnail_url(&self, render_model_name: &str) -> Result<String>
```

C++: `uint32_t GetRenderModelThumbnailURL(const char * pchRenderModelName, char * pchThumbnailURL, uint32_t unThumbnailURLLen, vr::EVRRenderModelError * peError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Returns the URL of the thumbnail image for this rendermodel
```

## `GetRenderModelOriginalPath`

```rust
fn get_render_model_original_path(&self, render_model_name: &str) -> Result<String>
```

C++: `uint32_t GetRenderModelOriginalPath(const char * pchRenderModelName, char * pchOriginalPath, uint32_t unOriginalPathLen, vr::EVRRenderModelError * peError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Provides a render model path that will load the unskinned model if the model name provided has been replace by the user. If the model
hasn't been replaced the path value will still be a valid path to load the model. Pass this to LoadRenderModel_Async, etc. to load the
model.
```

## `GetRenderModelErrorNameFromEnum`

```rust
fn get_render_model_error_name_from_enum(&self, error: EVRRenderModelError) -> Result<String>
```

C++: `const char * GetRenderModelErrorNameFromEnum(vr::EVRRenderModelError error)`

Valve:

```text
Returns a string for a render model error
```

