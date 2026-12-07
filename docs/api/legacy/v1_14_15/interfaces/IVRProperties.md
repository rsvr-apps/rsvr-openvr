# Properties (`IVRProperties_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::Properties`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::Properties>()`. Raw table: `sys::legacy::v1_14_15::IVRProperties_FnTable`.

## `ReadPropertyBatch`

```rust
fn read_property_batch(&self, container_handle: PropertyContainerHandle_t, batch: &mut [PropertyRead_t]) -> Result<()>
```

C++: `vr::ETrackedPropertyError ReadPropertyBatch(vr::PropertyContainerHandle_t ulContainerHandle, struct vr::PropertyRead_t * pBatch, uint32_t unBatchEntryCount)`

## `WritePropertyBatch`

```rust
fn write_property_batch(&self, container_handle: PropertyContainerHandle_t, batch: &[PropertyWrite_t]) -> Result<()>
```

C++: `vr::ETrackedPropertyError WritePropertyBatch(vr::PropertyContainerHandle_t ulContainerHandle, struct vr::PropertyWrite_t * pBatch, uint32_t unBatchEntryCount)`

## `GetPropErrorNameFromEnum`

```rust
fn get_prop_error_name_from_enum(&self, error: ETrackedPropertyError) -> Result<String>
```

C++: `const char * GetPropErrorNameFromEnum(vr::ETrackedPropertyError error)`

## `TrackedDeviceToPropertyContainer`

```rust
fn tracked_device_to_property_container(&self, device: TrackedDeviceIndex_t) -> Result<PropertyContainerHandle_t>
```

C++: `PropertyContainerHandle_t TrackedDeviceToPropertyContainer(vr::TrackedDeviceIndex_t nDevice)`

