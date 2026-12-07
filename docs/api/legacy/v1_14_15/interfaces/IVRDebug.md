# VrDebug (`IVRDebug_001`)

Rust: `rsvr_openvr::legacy::v1_14_15::VrDebug`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::VrDebug>()`. Raw table: `sys::legacy::v1_14_15::IVRDebug_FnTable`.

## `EmitVrProfilerEvent`

```rust
fn emit_vr_profiler_event(&self, message: &str) -> Result<()>
```

C++: `vr::EVRDebugError EmitVrProfilerEvent(const char * pchMessage)`

Valve:

```text
Create a vr profiler discrete event (point)
The event will be associated with the message provided in pchMessage, and the current
time will be used as the event timestamp.
```

## `BeginVrProfilerEvent`

```rust
fn begin_vr_profiler_event(&self) -> Result<VrProfilerEventHandle_t>
```

C++: `vr::EVRDebugError BeginVrProfilerEvent(vr::VrProfilerEventHandle_t * pHandleOut)`

Valve:

```text
Create an vr profiler duration event (line)
The current time will be used as the timestamp for the start of the line.
On success, pHandleOut will contain a handle valid for terminating this event.
```

## `FinishVrProfilerEvent`

```rust
fn finish_vr_profiler_event(&self, handle: VrProfilerEventHandle_t, message: &str) -> Result<()>
```

C++: `vr::EVRDebugError FinishVrProfilerEvent(vr::VrProfilerEventHandle_t hHandle, const char * pchMessage)`

Valve:

```text
Terminate a vr profiler event
The event associated with hHandle will be considered completed when this method is called.
The current time will be used assocaited to the termination time of the event, and
pchMessage will be used as the event title.
```

## `DriverDebugRequest`

```rust
fn driver_debug_request(&self, device_index: TrackedDeviceIndex_t, request: &str) -> Result<String>
```

C++: `uint32_t DriverDebugRequest(vr::TrackedDeviceIndex_t unDeviceIndex, const char * pchRequest, char * pchResponseBuffer, uint32_t unResponseBufferSize)`

String output: retried with the size OpenVR asks for.

Valve:

```text
Sends a request to the driver for the specified device and returns the response. The maximum response size is 32k,
but this method can be called with a smaller buffer. If the response exceeds the size of the buffer, it is truncated.
The size of the response including its terminating null is returned.
```

