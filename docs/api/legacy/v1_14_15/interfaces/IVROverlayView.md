# OverlayView (`IVROverlayView_003`)

Rust: `rsvr_openvr::legacy::v1_14_15::OverlayView`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::OverlayView>()`. Raw table: `sys::legacy::v1_14_15::IVROverlayView_FnTable`.

## `AcquireOverlayView`

```rust
fn acquire_overlay_view(&self, overlay_handle: VROverlayHandle_t) -> Result<(VRNativeDevice_t, VROverlayView_t)>
```

C++: `vr::EVROverlayError AcquireOverlayView(vr::VROverlayHandle_t ulOverlayHandle, struct vr::VRNativeDevice_t * pNativeDevice, struct vr::VROverlayView_t * pOverlayView, uint32_t unOverlayViewSize)`

Valve:

```text
Acquire an OverlayView_t from an overlay handle
The overlay view can be used to sample the contents directly by a native API. The
contents of the OverlayView_t will remain unchanged through the lifetime of the
OverlayView_t.
The caller acquires read privileges over the OverlayView_t, but should not
write to it.
AcquireOverlayView() may be called on the same ulOverlayHandle multiple times to
refresh the image contents. In this case the caller is strongly encouraged to re-use
the same pOverlayView for all re-acquisition calls.
If the producer has not yet queued an image, AcquireOverlayView will return success,
and the Texture_t will have the expected ETextureType. However, the Texture_t->handle
will be nullptr. Once the producer generates the first overlay frame, Texture_t->handle
will become a valid handle.
```

## `ReleaseOverlayView`

```rust
fn release_overlay_view(&self) -> Result<VROverlayView_t>
```

C++: `vr::EVROverlayError ReleaseOverlayView(struct vr::VROverlayView_t * pOverlayView)`

Valve:

```text
Release an acquired OverlayView_t
Denotes that pOverlayView will no longer require access to the resources it acquired in
all previous calls to AcquireOverlayView().
All OverlayView_t*'s provided to AcquireOverlayView() as pOverlayViews must be
passed into ReleaseOverlayView() in order for the underlying GPU resources to be freed.
```

## `PostOverlayEvent`

```rust
fn post_overlay_event(&self, overlay_handle: VROverlayHandle_t, event: &VREvent_t) -> Result<()>
```

C++: `void PostOverlayEvent(vr::VROverlayHandle_t ulOverlayHandle, const struct vr::VREvent_t * pvrEvent)`

Valve:

```text
Posts an overlay event
```

## `IsViewingPermitted`

```rust
fn is_viewing_permitted(&self, overlay_handle: VROverlayHandle_t) -> Result<bool>
```

C++: `bool IsViewingPermitted(vr::VROverlayHandle_t ulOverlayHandle)`

Valve:

```text
Determines whether this process is permitted to view an overlay's content.
```

