# Applications (`IVRApplications_008`)

Rust: `rsvr_openvr::Applications`, from `ctx.applications()`. Raw table: `sys::IVRApplications_FnTable`.

## `AddApplicationManifest`

```rust
fn add_application_manifest(&self, application_manifest_full_path: &str, temporary: bool) -> Result<()>
```

C++: `vr::EVRApplicationError AddApplicationManifest(const char * pchApplicationManifestFullPath, bool bTemporary)`

Valve:

```text
Adds an application manifest to the list to load when building the list of installed applications.
Temporary manifests are not automatically loaded
```

## `RemoveApplicationManifest`

```rust
fn remove_application_manifest(&self, application_manifest_full_path: &str) -> Result<()>
```

C++: `vr::EVRApplicationError RemoveApplicationManifest(const char * pchApplicationManifestFullPath)`

Valve:

```text
Removes an application manifest from the list to load when building the list of installed applications.
```

## `IsApplicationInstalled`

```rust
fn is_application_installed(&self, app_key: &str) -> Result<bool>
```

C++: `bool IsApplicationInstalled(const char * pchAppKey)`

Valve:

```text
Returns true if an application is installed
```

## `GetApplicationCount`

```rust
fn get_application_count(&self) -> Result<u32>
```

C++: `uint32_t GetApplicationCount()`

Valve:

```text
Returns the number of applications available in the list
```

## `GetApplicationKeyByIndex`

```rust
fn get_application_key_by_index(&self, application_index: u32) -> Result<String>
```

C++: `vr::EVRApplicationError GetApplicationKeyByIndex(uint32_t unApplicationIndex, char * pchAppKeyBuffer, uint32_t unAppKeyBufferLen)`

Valve:

```text
Returns the key of the specified application. The index is at least 0 and is less than the return
value of GetApplicationCount(). The buffer should be at least k_unMaxApplicationKeyLength in order to
fit the key.
```

## `GetApplicationKeyByProcessId`

```rust
fn get_application_key_by_process_id(&self, process_id: u32) -> Result<String>
```

C++: `vr::EVRApplicationError GetApplicationKeyByProcessId(uint32_t unProcessId, char * pchAppKeyBuffer, uint32_t unAppKeyBufferLen)`

Valve:

```text
Returns the key of the application for the specified Process Id. The buffer should be at least
k_unMaxApplicationKeyLength in order to fit the key.
```

## `LaunchApplication`

```rust
fn launch_application(&self, app_key: &str) -> Result<()>
```

C++: `vr::EVRApplicationError LaunchApplication(const char * pchAppKey)`

Valve:

```text
Launches the application. The existing scene application will exit and then the new application will start.
This call is not valid for dashboard overlay applications.
```

## `LaunchTemplateApplication`

```rust
fn launch_template_application(&self, template_app_key: &str, new_app_key: &str, keys: &[AppOverrideKeys_t]) -> Result<()>
```

C++: `vr::EVRApplicationError LaunchTemplateApplication(const char * pchTemplateAppKey, const char * pchNewAppKey, const struct vr::AppOverrideKeys_t * pKeys, uint32_t unKeys)`

Valve:

```text
Launches an instance of an application of type template, with its app key being pchNewAppKey (which must be unique) and optionally override sections
from the manifest file via AppOverrideKeys_t
```

## `LaunchApplicationFromMimeType`

```rust
fn launch_application_from_mime_type(&self, mime_type: &str, args: &str) -> Result<()>
```

C++: `vr::EVRApplicationError LaunchApplicationFromMimeType(const char * pchMimeType, const char * pchArgs)`

Valve:

```text
launches the application currently associated with this mime type and passes it the option args, typically the filename or object name of the item being launched
```

## `LaunchDashboardOverlay`

```rust
fn launch_dashboard_overlay(&self, app_key: &str) -> Result<()>
```

C++: `vr::EVRApplicationError LaunchDashboardOverlay(const char * pchAppKey)`

Valve:

```text
Launches the dashboard overlay application if it is not already running. This call is only valid for
dashboard overlay applications.
```

## `CancelApplicationLaunch`

```rust
fn cancel_application_launch(&self, app_key: &str) -> Result<bool>
```

C++: `bool CancelApplicationLaunch(const char * pchAppKey)`

Valve:

```text
Cancel a pending launch for an application
```

## `IdentifyApplication`

```rust
fn identify_application(&self, process_id: u32, app_key: &str) -> Result<()>
```

C++: `vr::EVRApplicationError IdentifyApplication(uint32_t unProcessId, const char * pchAppKey)`

Valve:

```text
Identifies a running application. OpenVR can't always tell which process started in response
to a URL. This function allows a URL handler (or the process itself) to identify the app key
for the now running application. Passing a process ID of 0 identifies the calling process.
The application must be one that's known to the system via a call to AddApplicationManifest.
```

## `GetApplicationProcessId`

```rust
fn get_application_process_id(&self, app_key: &str) -> Result<u32>
```

C++: `uint32_t GetApplicationProcessId(const char * pchAppKey)`

Valve:

```text
Returns the process ID for an application. Return 0 if the application was not found or is not running.
```

## `GetApplicationsErrorNameFromEnum`

```rust
fn get_applications_error_name_from_enum(&self, error: EVRApplicationError) -> Result<String>
```

C++: `const char * GetApplicationsErrorNameFromEnum(vr::EVRApplicationError error)`

Valve:

```text
Returns a string for an applications error
```

## `GetApplicationPropertyString`

```rust
fn get_application_property_string(&self, app_key: &str, property: EVRApplicationProperty) -> Result<String>
```

C++: `uint32_t GetApplicationPropertyString(const char * pchAppKey, vr::EVRApplicationProperty eProperty, char * pchPropertyValueBuffer, uint32_t unPropertyValueBufferLen, vr::EVRApplicationError * peError)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Returns a value for an application property. The required buffer size to fit this value will be returned.
```

## `GetApplicationPropertyBool`

```rust
fn get_application_property_bool(&self, app_key: &str, property: EVRApplicationProperty) -> Result<bool>
```

C++: `bool GetApplicationPropertyBool(const char * pchAppKey, vr::EVRApplicationProperty eProperty, vr::EVRApplicationError * peError)`

Valve:

```text
Returns a bool value for an application property. Returns false in all error cases.
```

## `GetApplicationPropertyUint64`

```rust
fn get_application_property_uint64(&self, app_key: &str, property: EVRApplicationProperty) -> Result<u64>
```

C++: `uint64_t GetApplicationPropertyUint64(const char * pchAppKey, vr::EVRApplicationProperty eProperty, vr::EVRApplicationError * peError)`

Valve:

```text
Returns a uint64 value for an application property. Returns 0 in all error cases.
```

## `SetApplicationAutoLaunch`

```rust
fn set_application_auto_launch(&self, app_key: &str, auto_launch: bool) -> Result<()>
```

C++: `vr::EVRApplicationError SetApplicationAutoLaunch(const char * pchAppKey, bool bAutoLaunch)`

Valve:

```text
Sets the application auto-launch flag. This is only valid for applications which return true for VRApplicationProperty_IsDashboardOverlay_Bool.
```

## `GetApplicationAutoLaunch`

```rust
fn get_application_auto_launch(&self, app_key: &str) -> Result<bool>
```

C++: `bool GetApplicationAutoLaunch(const char * pchAppKey)`

Valve:

```text
Gets the application auto-launch flag. This is only valid for applications which return true for VRApplicationProperty_IsDashboardOverlay_Bool.
```

## `SetDefaultApplicationForMimeType`

```rust
fn set_default_application_for_mime_type(&self, app_key: &str, mime_type: &str) -> Result<()>
```

C++: `vr::EVRApplicationError SetDefaultApplicationForMimeType(const char * pchAppKey, const char * pchMimeType)`

Valve:

```text
Adds this mime-type to the list of supported mime types for this application
```

## `GetDefaultApplicationForMimeType`

```rust
fn get_default_application_for_mime_type(&self, mime_type: &str) -> Result<Option<String>>
```

C++: `bool GetDefaultApplicationForMimeType(const char * pchMimeType, char * pchAppKeyBuffer, uint32_t unAppKeyBufferLen)`

Returns `None` when the call returns `false`.

Valve:

```text
return the app key that will open this mime type
```

## `GetApplicationSupportedMimeTypes`

```rust
fn get_application_supported_mime_types(&self, app_key: &str) -> Result<Option<String>>
```

C++: `bool GetApplicationSupportedMimeTypes(const char * pchAppKey, char * pchMimeTypesBuffer, uint32_t unMimeTypesBuffer)`

Returns `None` when the call returns `false`.

Valve:

```text
Get the list of supported mime types for this application, comma-delimited
```

## `GetApplicationsThatSupportMimeType`

```rust
fn get_applications_that_support_mime_type(&self, mime_type: &str) -> Result<String>
```

C++: `uint32_t GetApplicationsThatSupportMimeType(const char * pchMimeType, char * pchAppKeysThatSupportBuffer, uint32_t unAppKeysThatSupportBuffer)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Get the list of app-keys that support this mime type, comma-delimited, the return value is number of bytes you need to return the full string
```

## `GetApplicationLaunchArguments`

```rust
fn get_application_launch_arguments(&self, handle: u32) -> Result<String>
```

C++: `uint32_t GetApplicationLaunchArguments(uint32_t unHandle, char * pchArgs, uint32_t unArgs)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Get the args list from an app launch that had the process already running, you call this when you get a VREvent_ApplicationMimeTypeLoad
```

## `GetStartingApplication`

```rust
fn get_starting_application(&self) -> Result<String>
```

C++: `vr::EVRApplicationError GetStartingApplication(char * pchAppKeyBuffer, uint32_t unAppKeyBufferLen)`

Valve:

```text
Returns the app key for the application that is starting up
```

## `GetSceneApplicationState`

```rust
fn get_scene_application_state(&self) -> Result<EVRSceneApplicationState>
```

C++: `vr::EVRSceneApplicationState GetSceneApplicationState()`

Valve:

```text
Returns the application transition state
```

## `PerformApplicationPrelaunchCheck`

```rust
fn perform_application_prelaunch_check(&self, app_key: &str) -> Result<()>
```

C++: `vr::EVRApplicationError PerformApplicationPrelaunchCheck(const char * pchAppKey)`

Valve:

```text
Returns errors that would prevent the specified application from launching immediately. Calling this function will
cause the current scene application to quit, so only call it when you are actually about to launch something else.
What the caller should do about these failures depends on the failure:
VRApplicationError_OldApplicationQuitting - An existing application has been told to quit. Wait for a VREvent_ProcessQuit
and try again.
VRApplicationError_WaitingForChaperone    - Room setup is in progress. Wait for VREvent_ChaperoneRoomSetupCommitted and try again.
VRApplicationError_ApplicationAlreadyStarting - This application is already starting. This is a permanent failure.
VRApplicationError_LaunchInProgress	      - A different application is already starting. This is a permanent failure.
VRApplicationError_None                   - Go ahead and launch. Everything is clear.
```

## `GetSceneApplicationStateNameFromEnum`

```rust
fn get_scene_application_state_name_from_enum(&self, state: EVRSceneApplicationState) -> Result<String>
```

C++: `const char * GetSceneApplicationStateNameFromEnum(vr::EVRSceneApplicationState state)`

Valve:

```text
Returns a string for an application transition state
```

## `LaunchInternalProcess`

```rust
fn launch_internal_process(&self, binary_path: &str, arguments: &str, working_directory: Option<&str>) -> Result<()>
```

C++: `vr::EVRApplicationError LaunchInternalProcess(const char * pchBinaryPath, const char * pchArguments, const char * pchWorkingDirectory)`

`working_directory`: `None` passes NULL.

Valve:

```text
Starts a subprocess within the calling application. This
suppresses all application transition UI and automatically identifies the new executable
as part of the same application. On success the calling process should exit immediately.
If working directory is NULL or "" the directory portion of the binary path will be
the working directory.
```

## `RegisterSubprocess`

```rust
fn register_subprocess(&self, pid: u32) -> Result<()>
```

C++: `vr::EVRApplicationError RegisterSubprocess(uint32_t nPid)`

Valve:

```text
Registers a new subprocess launched by the calling application. This
suppresses all application transition UI and automatically identifies the new process
as part of the same application. On success the calling process should exit immediately.
```

## `GetCurrentSceneProcessId`

```rust
fn get_current_scene_process_id(&self) -> Result<u32>
```

C++: `uint32_t GetCurrentSceneProcessId()`

Valve:

```text
Returns the current scene process ID according to the application system. A scene process will get scene
focus once it starts rendering, but it will appear here once it calls VR_Init with the Scene application
type.
```

