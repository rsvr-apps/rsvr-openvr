# Resources (`IVRResources_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::Resources`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::Resources>()`. Raw table: `sys::legacy::v1_14_15::IVRResources_FnTable`.

## `LoadSharedResource`

```rust
unsafe fn load_shared_resource(&self, resource_name: &str, buffer: *mut c_char, buffer_len: u32) -> Result<u32>
```

C++: `uint32_t LoadSharedResource(const char * pchResourceName, char * pchBuffer, uint32_t unBufferLen)`

Valve:

```text
Loads the specified resource into the provided buffer if large enough.
Returns the size in bytes of the buffer required to hold the specified resource.
```

## `GetResourceFullPath`

```rust
fn get_resource_full_path(&self, resource_name: &str, resource_type_directory: &str) -> Result<String>
```

C++: `uint32_t GetResourceFullPath(const char * pchResourceName, const char * pchResourceTypeDirectory, char * pchPathBuffer, uint32_t unBufferLen)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Provides the full path to the specified resource. Resource names can include named directories for
drivers and other things, and this resolves all of those and returns the actual physical path.
pchResourceTypeDirectory is the subdirectory of resources to look in.
```

