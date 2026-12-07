# Notifications (`IVRNotifications_002`)

Rust: `rsvr_openvr::legacy::v1_14_15::Notifications`, from `ctx.get::<rsvr_openvr::legacy::v1_14_15::Notifications>()`. Raw table: `sys::legacy::v1_14_15::IVRNotifications_FnTable`.

## `CreateNotification`

```rust
fn create_notification(&self, overlay_handle: VROverlayHandle_t, user_value: u64, r#type: EVRNotificationType, text: &str, style: EVRNotificationStyle, image: &NotificationBitmap_t) -> Result<VRNotificationId>
```

C++: `vr::EVRNotificationError CreateNotification(vr::VROverlayHandle_t ulOverlayHandle, uint64_t ulUserValue, vr::EVRNotificationType type, const char * pchText, vr::EVRNotificationStyle style, const struct vr::NotificationBitmap_t * pImage, vr::VRNotificationId * pNotificationId)`

Valve:

```text
Create a notification and enqueue it to be shown to the user.
An overlay handle is required to create a notification, as otherwise it would be impossible for a user to act on it.
To create a two-line notification, use a line break ('\n') to split the text into two lines.
The pImage argument may be NULL, in which case the specified overlay's icon will be used instead.
```

## `RemoveNotification`

```rust
fn remove_notification(&self, notification_id: VRNotificationId) -> Result<()>
```

C++: `vr::EVRNotificationError RemoveNotification(vr::VRNotificationId notificationId)`

Valve:

```text
Destroy a notification, hiding it first if it currently shown to the user.
```

