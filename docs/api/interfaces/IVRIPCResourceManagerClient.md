# IpcResourceManagerClient (`IVRIPCResourceManagerClient_003`)

Rust: `rsvr_openvr::IpcResourceManagerClient`, from `ctx.ipc_resource_manager_client()`. Raw table: `sys::IVRIPCResourceManagerClient_FnTable`.

## `NewSharedVulkanImage`

```rust
fn new_shared_vulkan_image(&self, image_format: u32, width: u32, height: u32, renderable: bool, mappable: bool, compute_access: bool, mip_levels: u32, array_layer_count: u32, additional_vk_create_flags: u32, additional_vk_usage_flags: u32) -> Result<Option<SharedTextureHandle_t>>
```

C++: `bool NewSharedVulkanImage(uint32_t nImageFormat, uint32_t nWidth, uint32_t nHeight, bool bRenderable, bool bMappable, bool bComputeAccess, uint32_t unMipLevels, uint32_t unArrayLayerCount, uint32_t unAdditionalVkCreateFlags, uint32_t unAdditionalVkUsageFlags, vr::SharedTextureHandle_t * pSharedHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Create a new tracked Vulkan Image
nImageFormat: in VkFormat
```

## `NewSharedVulkanBuffer`

```rust
fn new_shared_vulkan_buffer(&self, size: u32, usage_flags: u32) -> Result<Option<SharedTextureHandle_t>>
```

C++: `bool NewSharedVulkanBuffer(uint32_t nSize, uint32_t nUsageFlags, vr::SharedTextureHandle_t * pSharedHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Create a new tracked Vulkan Buffer
```

## `NewSharedVulkanSemaphore`

```rust
fn new_shared_vulkan_semaphore(&self, counting: bool) -> Result<Option<SharedTextureHandle_t>>
```

C++: `bool NewSharedVulkanSemaphore(bool bCounting, vr::SharedTextureHandle_t * pSharedHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Create a new tracked Vulkan Semaphore
```

## `RefResource`

```rust
fn ref_resource(&self, shared_handle: SharedTextureHandle_t) -> Result<Option<u64>>
```

C++: `bool RefResource(vr::SharedTextureHandle_t hSharedHandle, uint64_t * pNewIpcHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Grab a reference to hSharedHandle, and optionally generate a new IPC handle if pNewIpcHandle is not nullptr
```

## `UnrefResource`

```rust
fn unref_resource(&self, shared_handle: SharedTextureHandle_t) -> Result<bool>
```

C++: `bool UnrefResource(vr::SharedTextureHandle_t hSharedHandle)`

Valve:

```text
Drop a reference to hSharedHandle
```

## `GetDmabufFormats`

```rust
fn get_dmabuf_formats(&self) -> Result<Option<(u32, u32)>>
```

C++: `bool GetDmabufFormats(uint32_t * pOutFormatCount, uint32_t * pOutFormats)`

Returns `None` when the call returns `false`.

Valve:

```text
Get all the DRM formats we support using DMA-BUF images for.
pOutFormatCount and pOutFormats function like Vulkan:
- If pOutFormats is NULL, then pOutFormatCount will be overwritten with the format count.
- If pOutFormats is not NULL, then pOutFormatCount specifies the size of the pOutFormats array,
and will be overwritten with the number of formats written to the array.
If the function fails, false is returned, and pOutFormatCount will be 0.
Supported on Linux only.
```

## `GetDmabufModifiers`

```rust
fn get_dmabuf_modifiers(&self, application_type: EVRApplicationType, drm_format: u32) -> Result<Option<(u32, u64)>>
```

C++: `bool GetDmabufModifiers(vr::EVRApplicationType eApplicationType, uint32_t unDRMFormat, uint32_t * pOutModifierCount, uint64_t * pOutModifiers)`

Returns `None` when the call returns `false`.

Valve:

```text
Get dmabuf modifiers we are allowed to use.
pOutModifierCount and pOutModifiers function like Vulkan:
- If pOutModifiers is NULL, then pOutModifierCount will be overwritten with the modifier count.
- If pOutModifiers is not NULL, then pOutModifierCount specifies the size of the pOutModifiers array,
and will be overwritten with the number of modifiers written to the array.
If modifiers are not supported, a single DRM_FORMAT_MOD_INVALID entry will be returned.
If the function fails, false is returned, and pOutModifierCount will be 0.
Supported on Linux only.
```

## `ImportDmabuf`

```rust
fn import_dmabuf(&self, application_type: EVRApplicationType) -> Result<Option<(DmabufAttributes_t, SharedTextureHandle_t)>>
```

C++: `bool ImportDmabuf(vr::EVRApplicationType eApplicationType, vr::DmabufAttributes_t * pDmabufAttributes, vr::SharedTextureHandle_t * pSharedHandle)`

Returns `None` when the call returns `false`.

Valve:

```text
Import a dmabuf directly.
Note: the FD you pass in will be dup'ed, so you must close it yourself.
This function does NOT take ownership of the fd you pass in.
Supported on Linux only.
```

## `ReceiveSharedFd`

```rust
fn receive_shared_fd(&self, ipc_handle: u64) -> Result<Option<i32>>
```

C++: `bool ReceiveSharedFd(uint64_t ulIpcHandle, int * pOutFd)`

Returns `None` when the call returns `false`.

Valve:

```text
Consumes an IPC handle (eg. from RefResource) and returns a file-descriptor.
Caller acquires ownership of fd and is responsible for closing it.
Supported on Linux only.
```

## `DestructIVRIPCResourceManagerClient`

```rust
fn destruct_ivripc_resource_manager_client(&self) -> Result<()>
```

C++: `void DestructIVRIPCResourceManagerClient()`

