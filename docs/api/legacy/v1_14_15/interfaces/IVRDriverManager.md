# DriverManager (`IVRDriverManager_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::DriverManager`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::DriverManager>()`. Raw table: `sys::legacy::v1_14_15::IVRDriverManager_FnTable`.

## `GetDriverCount`

```rust
fn get_driver_count(&self) -> Result<u32>
```

C++: `uint32_t GetDriverCount()`

## `GetDriverName`

```rust
fn get_driver_name(&self, driver: DriverId_t) -> Result<String>
```

C++: `uint32_t GetDriverName(vr::DriverId_t nDriver, char * pchValue, uint32_t unBufferSize)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Returns the length of the number of bytes necessary to hold this string including the trailing null.
```

## `GetDriverHandle`

```rust
fn get_driver_handle(&self, driver_name: &str) -> Result<DriverHandle_t>
```

C++: `DriverHandle_t GetDriverHandle(const char * pchDriverName)`

## `IsEnabled`

```rust
fn is_enabled(&self, driver: DriverId_t) -> Result<bool>
```

C++: `bool IsEnabled(vr::DriverId_t nDriver)`

