# Settings (`IVRSettings_003`)

Rust: `rsvr_openvr::legacy::v1_14_15::Settings`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::Settings>()`. Raw table: `sys::legacy::v1_14_15::IVRSettings_FnTable`.

## `GetSettingsErrorNameFromEnum`

```rust
fn get_settings_error_name_from_enum(&self, error: EVRSettingsError) -> Result<String>
```

C++: `const char * GetSettingsErrorNameFromEnum(vr::EVRSettingsError eError)`

## `SetBool`

```rust
fn set_bool(&self, section: &str, settings_key: &str, value: bool) -> Result<()>
```

C++: `void SetBool(const char * pchSection, const char * pchSettingsKey, bool bValue, vr::EVRSettingsError * peError)`

## `SetInt32`

```rust
fn set_int32(&self, section: &str, settings_key: &str, value: i32) -> Result<()>
```

C++: `void SetInt32(const char * pchSection, const char * pchSettingsKey, int32_t nValue, vr::EVRSettingsError * peError)`

## `SetFloat`

```rust
fn set_float(&self, section: &str, settings_key: &str, value: f32) -> Result<()>
```

C++: `void SetFloat(const char * pchSection, const char * pchSettingsKey, float flValue, vr::EVRSettingsError * peError)`

## `SetString`

```rust
fn set_string(&self, section: &str, settings_key: &str, value: &str) -> Result<()>
```

C++: `void SetString(const char * pchSection, const char * pchSettingsKey, const char * pchValue, vr::EVRSettingsError * peError)`

## `GetBool`

```rust
fn get_bool(&self, section: &str, settings_key: &str) -> Result<bool>
```

C++: `bool GetBool(const char * pchSection, const char * pchSettingsKey, vr::EVRSettingsError * peError)`

Valve:

```text
Users of the system need to provide a proper default in default.vrsettings in the resources/settings/ directory
of either the runtime or the driver_xxx directory. Otherwise the default will be false, 0, 0.0 or ""
```

## `GetInt32`

```rust
fn get_int32(&self, section: &str, settings_key: &str) -> Result<i32>
```

C++: `int32_t GetInt32(const char * pchSection, const char * pchSettingsKey, vr::EVRSettingsError * peError)`

## `GetFloat`

```rust
fn get_float(&self, section: &str, settings_key: &str) -> Result<f32>
```

C++: `float GetFloat(const char * pchSection, const char * pchSettingsKey, vr::EVRSettingsError * peError)`

## `GetString`

```rust
fn get_string(&self, section: &str, settings_key: &str) -> Result<String>
```

C++: `void GetString(const char * pchSection, const char * pchSettingsKey, char * pchValue, uint32_t unValueLen, vr::EVRSettingsError * peError)`

## `RemoveSection`

```rust
fn remove_section(&self, section: &str) -> Result<()>
```

C++: `void RemoveSection(const char * pchSection, vr::EVRSettingsError * peError)`

## `RemoveKeyInSection`

```rust
fn remove_key_in_section(&self, section: &str, settings_key: &str) -> Result<()>
```

C++: `void RemoveKeyInSection(const char * pchSection, const char * pchSettingsKey, vr::EVRSettingsError * peError)`

