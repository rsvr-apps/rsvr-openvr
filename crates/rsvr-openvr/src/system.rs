use crate::context::{call, read_string};
use crate::error::{Error, Result};
use crate::event::Event;
use crate::sys::{self, ETrackedDeviceProperty as Prop, ETrackedPropertyError as PropErr};

/// Index of a tracked device. The headset is always [`HMD`].
pub type DeviceIndex = sys::TrackedDeviceIndex_t;
/// The headset's device index.
pub const HMD: DeviceIndex = sys::k_unTrackedDeviceIndex_Hmd;
/// How many device slots exist (`k_unMaxTrackedDeviceCount`).
pub const MAX_DEVICES: usize = sys::k_unMaxTrackedDeviceCount as usize;

/// `IVRSystem`: tracked devices, their properties and poses, and events.
pub struct System<'c> {
    pub(crate) t: &'c sys::IVRSystem_FnTable,
}

macro_rules! sys_call { ($s:ident . $($t:tt)*) => { call!($s.t, "IVRSystem", $($t)*) } }

fn prop_result<T>(v: T, e: PropErr) -> Result<T> {
    if e == PropErr::TrackedProp_Success { Ok(v) } else { Err(Error::Property(e)) }
}

impl<'c> System<'c> {
    /// The raw function table, for methods the safe API doesn't wrap.
    pub fn raw(&self) -> &'c sys::IVRSystem_FnTable {
        self.t
    }

    /// What kind of device is in a slot (`TrackedDeviceClass_Invalid` = empty).
    pub fn device_class(&self, i: DeviceIndex) -> Result<sys::ETrackedDeviceClass> {
        Ok(sys_call!(self.GetTrackedDeviceClass(i)))
    }

    pub fn is_connected(&self, i: DeviceIndex) -> Result<bool> {
        Ok(sys_call!(self.IsTrackedDeviceConnected(i)))
    }

    /// Every occupied device slot with its class.
    pub fn devices(&self) -> Result<Vec<(DeviceIndex, sys::ETrackedDeviceClass)>> {
        let mut out = Vec::new();
        for i in 0..MAX_DEVICES as DeviceIndex {
            let c = self.device_class(i)?;
            if c != sys::ETrackedDeviceClass::TrackedDeviceClass_Invalid {
                out.push((i, c));
            }
        }
        Ok(out)
    }

    pub fn string_property(&self, i: DeviceIndex, p: Prop) -> Result<String> {
        read_string(|buf, len| {
            let mut e = PropErr::TrackedProp_Success;
            let n = sys_call!(self.GetStringTrackedDeviceProperty(i, p, buf, len, &mut e));
            if e == PropErr::TrackedProp_BufferTooSmall { Ok(n) } else { prop_result(n, e) }
        })
    }

    pub fn bool_property(&self, i: DeviceIndex, p: Prop) -> Result<bool> {
        let mut e = PropErr::TrackedProp_Success;
        let v = sys_call!(self.GetBoolTrackedDeviceProperty(i, p, &mut e));
        prop_result(v, e)
    }

    pub fn float_property(&self, i: DeviceIndex, p: Prop) -> Result<f32> {
        let mut e = PropErr::TrackedProp_Success;
        let v = sys_call!(self.GetFloatTrackedDeviceProperty(i, p, &mut e));
        prop_result(v, e)
    }

    pub fn int32_property(&self, i: DeviceIndex, p: Prop) -> Result<i32> {
        let mut e = PropErr::TrackedProp_Success;
        let v = sys_call!(self.GetInt32TrackedDeviceProperty(i, p, &mut e));
        prop_result(v, e)
    }

    pub fn uint64_property(&self, i: DeviceIndex, p: Prop) -> Result<u64> {
        let mut e = PropErr::TrackedProp_Success;
        let v = sys_call!(self.GetUint64TrackedDeviceProperty(i, p, &mut e));
        prop_result(v, e)
    }

    pub fn matrix34_property(&self, i: DeviceIndex, p: Prop) -> Result<sys::HmdMatrix34_t> {
        let mut e = PropErr::TrackedProp_Success;
        let v = sys_call!(self.GetMatrix34TrackedDeviceProperty(i, p, &mut e));
        prop_result(v, e)
    }

    /// Poses of every device slot, predicted `seconds_ahead` (0 = now).
    pub fn device_poses(&self, origin: sys::ETrackingUniverseOrigin, seconds_ahead: f32) -> Result<Vec<sys::TrackedDevicePose_t>> {
        let mut poses = vec![sys::TrackedDevicePose_t::default(); MAX_DEVICES];
        sys_call!(self.GetDeviceToAbsoluteTrackingPose(origin, seconds_ahead, poses.as_mut_ptr(), poses.len() as u32));
        Ok(poses)
    }

    pub fn controller_role(&self, i: DeviceIndex) -> Result<sys::ETrackedControllerRole> {
        Ok(sys_call!(self.GetControllerRoleForTrackedDeviceIndex(i)))
    }

    /// The device holding a role, if any (e.g. the left hand controller).
    pub fn device_for_role(&self, role: sys::ETrackedControllerRole) -> Result<Option<DeviceIndex>> {
        let i = sys_call!(self.GetTrackedDeviceIndexForControllerRole(role));
        Ok((i != sys::k_unTrackedDeviceIndexInvalid).then_some(i))
    }

    pub fn activity_level(&self, i: DeviceIndex) -> Result<sys::EDeviceActivityLevel> {
        Ok(sys_call!(self.GetTrackedDeviceActivityLevel(i)))
    }

    /// Legacy controller state (buttons and axes). Prefer [`crate::Input`].
    pub fn controller_state(&self, i: DeviceIndex) -> Result<Option<sys::VRControllerState_t>> {
        let mut s = sys::VRControllerState_t::default();
        let ok = sys_call!(self.GetControllerState(i, &mut s, size_of::<sys::VRControllerState_t>() as u32));
        Ok(ok.then_some(s))
    }

    /// Legacy haptic pulse; `axis` 0, at most 3999 µs.
    pub fn trigger_haptic_pulse(&self, i: DeviceIndex, axis: u32, micros: u16) -> Result<()> {
        sys_call!(self.TriggerHapticPulse(i, axis, micros));
        Ok(())
    }

    /// Next queued system event, or `None` when the queue is empty. Poll
    /// until `None` every frame.
    pub fn poll_event(&self) -> Result<Option<Event>> {
        let mut e = sys::VREvent_t::default();
        let got = sys_call!(self.PollNextEvent(&mut e, size_of::<sys::VREvent_t>() as u32));
        Ok(got.then_some(Event { raw: e }))
    }

    /// Recommended per-eye render target size in pixels.
    pub fn recommended_render_size(&self) -> Result<(u32, u32)> {
        let (mut w, mut h) = (0, 0);
        sys_call!(self.GetRecommendedRenderTargetSize(&mut w, &mut h));
        Ok((w, h))
    }

    /// Raw projection tangents `(left, right, top, bottom)` for an eye.
    pub fn projection_raw(&self, eye: sys::EVREye) -> Result<(f32, f32, f32, f32)> {
        let (mut l, mut r, mut t, mut b) = (0.0, 0.0, 0.0, 0.0);
        sys_call!(self.GetProjectionRaw(eye, &mut l, &mut r, &mut t, &mut b));
        Ok((l, r, t, b))
    }

    /// Seconds since the last vsync and the frame counter, if known.
    pub fn time_since_last_vsync(&self) -> Result<Option<(f32, u64)>> {
        let (mut s, mut f) = (0.0, 0);
        let ok = sys_call!(self.GetTimeSinceLastVsync(&mut s, &mut f));
        Ok(ok.then_some((s, f)))
    }

    /// Standing origin relative to the seated zero pose.
    pub fn seated_zero_to_standing(&self) -> Result<sys::HmdMatrix34_t> {
        Ok(sys_call!(self.GetSeatedZeroPoseToStandingAbsoluteTrackingPose()))
    }

    /// Standing origin in raw (driver) space: where the playspace sits.
    pub fn raw_zero_to_standing(&self) -> Result<sys::HmdMatrix34_t> {
        Ok(sys_call!(self.GetRawZeroPoseToStandingAbsoluteTrackingPose()))
    }

    /// Whether the user's attention has been taken by the dashboard (or
    /// another app's input focus).
    pub fn is_input_available(&self) -> Result<bool> {
        Ok(sys_call!(self.IsInputAvailable()))
    }
}
