# IoBuffer (`IVRIOBuffer_002`)

Rust: `rsvr_openvr::legacy::v1_14_15::IoBuffer`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::IoBuffer>()`. Raw table: `sys::legacy::v1_14_15::IVRIOBuffer_FnTable`.

## `Open`

```rust
fn open(&self, path: &str, mode: EIOBufferMode, element_size: u32, elements: u32) -> Result<IOBufferHandle_t>
```

C++: `vr::EIOBufferError Open(const char * pchPath, vr::EIOBufferMode mode, uint32_t unElementSize, uint32_t unElements, vr::IOBufferHandle_t * pulBuffer)`

Valve:

```text
opens an existing or creates a new IOBuffer of unSize bytes
```

## `Close`

```rust
fn close(&self, buffer: IOBufferHandle_t) -> Result<()>
```

C++: `vr::EIOBufferError Close(vr::IOBufferHandle_t ulBuffer)`

Valve:

```text
closes a previously opened or created buffer
```

## `Read`

```rust
unsafe fn read(&self, buffer: IOBufferHandle_t, dst: *mut c_void, bytes: u32) -> Result<u32>
```

C++: `vr::EIOBufferError Read(vr::IOBufferHandle_t ulBuffer, void * pDst, uint32_t unBytes, uint32_t * punRead)`

Valve:

```text
reads up to unBytes from buffer into *pDst, returning number of bytes read in *punRead
```

## `Write`

```rust
unsafe fn write(&self, buffer: IOBufferHandle_t, src: *mut c_void, bytes: u32) -> Result<()>
```

C++: `vr::EIOBufferError Write(vr::IOBufferHandle_t ulBuffer, void * pSrc, uint32_t unBytes)`

Valve:

```text
writes unBytes of data from *pSrc into a buffer.
```

## `PropertyContainer`

```rust
fn property_container(&self, buffer: IOBufferHandle_t) -> Result<PropertyContainerHandle_t>
```

C++: `vr::PropertyContainerHandle_t PropertyContainer(vr::IOBufferHandle_t ulBuffer)`

Valve:

```text
retrieves the property container of an buffer.
```

## `HasReaders`

```rust
fn has_readers(&self, buffer: IOBufferHandle_t) -> Result<bool>
```

C++: `bool HasReaders(vr::IOBufferHandle_t ulBuffer)`

Valve:

```text
inexpensively checks for readers to allow writers to fast-fail potentially expensive copies and writes.
```

