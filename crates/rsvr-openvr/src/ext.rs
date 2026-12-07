//! Hand-written conveniences on top of the generated API.

use crate::sys::{self, legacy::v1_14_15 as old};
use crate::{Context, Result, System};

/// Index of a tracked device. The headset is always [`HMD`].
pub type DeviceIndex = sys::TrackedDeviceIndex_t;
/// The headset's device index.
pub const HMD: DeviceIndex = sys::k_unTrackedDeviceIndex_Hmd;
/// How many device slots exist (`k_unMaxTrackedDeviceCount`).
pub const MAX_DEVICES: usize = sys::k_unMaxTrackedDeviceCount as usize;
/// "Any device" for input queries (`k_ulInvalidInputValueHandle`).
pub const ANY_DEVICE: sys::VRInputValueHandle_t = sys::k_ulInvalidInputValueHandle;

impl System<'_> {
    /// Every occupied device slot with its class.
    pub fn devices(&self) -> Result<Vec<(DeviceIndex, sys::ETrackedDeviceClass)>> {
        let mut out = Vec::new();
        for i in 0..MAX_DEVICES as DeviceIndex {
            let c = self.get_tracked_device_class(i)?;
            if c != sys::ETrackedDeviceClass::TrackedDeviceClass_Invalid {
                out.push((i, c));
            }
        }
        Ok(out)
    }

    /// Poses of every device slot, predicted `seconds_ahead` (0 = now).
    pub fn device_poses(&self, origin: sys::ETrackingUniverseOrigin, seconds_ahead: f32) -> Result<Vec<sys::TrackedDevicePose_t>> {
        let mut poses = vec![sys::TrackedDevicePose_t::default(); MAX_DEVICES];
        self.get_device_to_absolute_tracking_pose(origin, seconds_ahead, &mut poses)?;
        Ok(poses)
    }
}

impl Context {
    /// Place an overlay relative to another one, so it moves with it.
    ///
    /// Valve removed `SetOverlayTransformOverlayRelative` after
    /// `IVROverlay_024`; this calls it through that version, which SteamVR
    /// still serves. Handles are shared between interface versions.
    pub fn set_overlay_transform_overlay_relative(&self, overlay: sys::VROverlayHandle_t, parent: sys::VROverlayHandle_t, parent_to_overlay: &sys::HmdMatrix34_t) -> Result<()> {
        let m = old::HmdMatrix34_t { m: parent_to_overlay.m };
        self.get::<crate::legacy::v1_14_15::Overlay>()?.set_overlay_transform_overlay_relative(overlay, parent, &m)
    }
}
