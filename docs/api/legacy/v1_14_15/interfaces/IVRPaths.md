# Paths (`IVRPaths_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::Paths`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::Paths>()`. Raw table: `sys::legacy::v1_14_15::IVRPaths_FnTable`.

## `ReadPathBatch`

```rust
fn read_path_batch(&self, root_handle: PropertyContainerHandle_t, batch: &mut [PathRead_t]) -> Result<()>
```

C++: `vr::ETrackedPropertyError ReadPathBatch(vr::PropertyContainerHandle_t ulRootHandle, struct vr::PathRead_t * pBatch, uint32_t unBatchEntryCount)`

## `WritePathBatch`

```rust
fn write_path_batch(&self, root_handle: PropertyContainerHandle_t, batch: &[PathWrite_t]) -> Result<()>
```

C++: `vr::ETrackedPropertyError WritePathBatch(vr::PropertyContainerHandle_t ulRootHandle, struct vr::PathWrite_t * pBatch, uint32_t unBatchEntryCount)`

## `StringToHandle`

```rust
fn string_to_handle(&self, path: &str) -> Result<PathHandle_t>
```

C++: `vr::ETrackedPropertyError StringToHandle(vr::PathHandle_t * pHandle, const char * pchPath)`

## `HandleToString`

```rust
unsafe fn handle_to_string(&self, handle: PathHandle_t, buffer: *mut c_char, buffer_size: u32) -> Result<u32>
```

C++: `vr::ETrackedPropertyError HandleToString(vr::PathHandle_t pHandle, char * pchBuffer, uint32_t unBufferSize, uint32_t * punBufferSizeUsed)`

