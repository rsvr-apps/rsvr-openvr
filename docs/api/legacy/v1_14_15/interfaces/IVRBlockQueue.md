# BlockQueue (`IVRBlockQueue_004`)

Rust: `rsvr_openvr::legacy::v1_14_15::BlockQueue`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::BlockQueue>()`. Raw table: `sys::legacy::v1_14_15::IVRBlockQueue_FnTable`.

## `Create`

```rust
fn create(&self, path: &str, block_data_size: u32, block_header_size: u32, block_count: u32) -> Result<PropertyContainerHandle_t>
```

C++: `vr::EBlockQueueError Create(vr::PropertyContainerHandle_t * pulQueueHandle, const char * pchPath, uint32_t unBlockDataSize, uint32_t unBlockHeaderSize, uint32_t unBlockCount)`

## `Connect`

```rust
fn connect(&self, path: &str) -> Result<PropertyContainerHandle_t>
```

C++: `vr::EBlockQueueError Connect(vr::PropertyContainerHandle_t * pulQueueHandle, const char * pchPath)`

## `Destroy`

```rust
fn destroy(&self, queue_handle: PropertyContainerHandle_t) -> Result<()>
```

C++: `vr::EBlockQueueError Destroy(vr::PropertyContainerHandle_t ulQueueHandle)`

## `AcquireWriteOnlyBlock`

```rust
unsafe fn acquire_write_only_block(&self, queue_handle: PropertyContainerHandle_t, buffer: *mut *mut c_void) -> Result<PropertyContainerHandle_t>
```

C++: `vr::EBlockQueueError AcquireWriteOnlyBlock(vr::PropertyContainerHandle_t ulQueueHandle, vr::PropertyContainerHandle_t * pulBlockHandle, void ** ppvBuffer)`

## `ReleaseWriteOnlyBlock`

```rust
fn release_write_only_block(&self, queue_handle: PropertyContainerHandle_t, block_handle: PropertyContainerHandle_t) -> Result<()>
```

C++: `vr::EBlockQueueError ReleaseWriteOnlyBlock(vr::PropertyContainerHandle_t ulQueueHandle, vr::PropertyContainerHandle_t ulBlockHandle)`

## `WaitAndAcquireReadOnlyBlock`

```rust
unsafe fn wait_and_acquire_read_only_block(&self, queue_handle: PropertyContainerHandle_t, buffer: *mut *const c_void, read_type: EBlockQueueReadType, timeout_ms: u32) -> Result<PropertyContainerHandle_t>
```

C++: `vr::EBlockQueueError WaitAndAcquireReadOnlyBlock(vr::PropertyContainerHandle_t ulQueueHandle, vr::PropertyContainerHandle_t * pulBlockHandle, const void ** ppvBuffer, vr::EBlockQueueReadType eReadType, uint32_t unTimeoutMs)`

## `AcquireReadOnlyBlock`

```rust
unsafe fn acquire_read_only_block(&self, queue_handle: PropertyContainerHandle_t, buffer: *mut *const c_void, read_type: EBlockQueueReadType) -> Result<PropertyContainerHandle_t>
```

C++: `vr::EBlockQueueError AcquireReadOnlyBlock(vr::PropertyContainerHandle_t ulQueueHandle, vr::PropertyContainerHandle_t * pulBlockHandle, const void ** ppvBuffer, vr::EBlockQueueReadType eReadType)`

## `ReleaseReadOnlyBlock`

```rust
fn release_read_only_block(&self, queue_handle: PropertyContainerHandle_t, block_handle: PropertyContainerHandle_t) -> Result<()>
```

C++: `vr::EBlockQueueError ReleaseReadOnlyBlock(vr::PropertyContainerHandle_t ulQueueHandle, vr::PropertyContainerHandle_t ulBlockHandle)`

## `QueueHasReader`

```rust
fn queue_has_reader(&self, queue_handle: PropertyContainerHandle_t) -> Result<bool>
```

C++: `vr::EBlockQueueError QueueHasReader(vr::PropertyContainerHandle_t ulQueueHandle, bool * pbHasReaders)`

