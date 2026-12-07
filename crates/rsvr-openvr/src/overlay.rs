use crate::context::{call, cstring, read_string};
use crate::error::{Error, Result, check};
use crate::event::Event;
use crate::sys::{self, EVROverlayError as E};

/// An overlay, as returned by [`Overlay::create`]. Plain data: destroying it
/// is explicit ([`Overlay::destroy`]); SteamVR destroys all of an app's
/// overlays when the app disconnects.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct OverlayHandle(pub sys::VROverlayHandle_t);

/// `IVROverlay`: 2D panels in VR (windows, HUDs, dashboard tabs).
pub struct Overlay<'c> {
    pub(crate) t: &'c sys::IVROverlay_FnTable,
    pub(crate) ctx: &'c crate::Context,
}

macro_rules! ov { ($s:ident . $($t:tt)*) => { call!($s.t, "IVROverlay", $($t)*) } }
macro_rules! ovr { ($($t:tt)*) => { check!(ov!($($t)*), Overlay, E::VROverlayError_None) } }

/// Where an overlay is placed.
#[derive(Copy, Clone, Debug)]
pub enum Placement {
    /// Fixed in a tracking space.
    Absolute(sys::ETrackingUniverseOrigin, sys::HmdMatrix34_t),
    /// Attached to a tracked device (a hand, the headset).
    Device(sys::TrackedDeviceIndex_t, sys::HmdMatrix34_t),
    /// Relative to another overlay: moves with it. Valve removed this from
    /// `IVROverlay` after version 024; it goes through `IVROverlay_024`,
    /// which SteamVR still serves.
    Overlay(OverlayHandle, sys::HmdMatrix34_t),
}

impl<'c> Overlay<'c> {
    pub fn raw(&self) -> &'c sys::IVROverlay_FnTable {
        self.t
    }

    /// Create an overlay. `key` must be unique on the system (use a
    /// reverse-DNS prefix); `name` is shown to the user.
    pub fn create(&self, key: &str, name: &str) -> Result<OverlayHandle> {
        let (k, n) = (cstring(key)?, cstring(name)?);
        let mut h = 0;
        ovr!(self.CreateOverlay(k.as_ptr(), n.as_ptr(), &mut h))?;
        Ok(OverlayHandle(h))
    }

    /// Create a dashboard tab: returns `(main, thumbnail)`.
    pub fn create_dashboard(&self, key: &str, name: &str) -> Result<(OverlayHandle, OverlayHandle)> {
        let (k, n) = (cstring(key)?, cstring(name)?);
        let (mut m, mut t) = (0, 0);
        ovr!(self.CreateDashboardOverlay(k.as_ptr(), n.as_ptr(), &mut m, &mut t))?;
        Ok((OverlayHandle(m), OverlayHandle(t)))
    }

    /// Find an overlay by key, including other apps' overlays.
    pub fn find(&self, key: &str) -> Result<Option<OverlayHandle>> {
        let k = cstring(key)?;
        let mut h = 0;
        match ov!(self.FindOverlay(k.as_ptr(), &mut h)) {
            E::VROverlayError_None => Ok(Some(OverlayHandle(h))),
            E::VROverlayError_UnknownOverlay => Ok(None),
            e => Err(Error::Overlay(e)),
        }
    }

    pub fn destroy(&self, h: OverlayHandle) -> Result<()> {
        ovr!(self.DestroyOverlay(h.0))
    }

    pub fn key(&self, h: OverlayHandle) -> Result<String> {
        read_string(|buf, len| {
            let mut e = E::VROverlayError_None;
            let n = ov!(self.GetOverlayKey(h.0, buf, len, &mut e));
            if e == E::VROverlayError_None || e == E::VROverlayError_ArrayTooSmall { Ok(n) } else { Err(Error::Overlay(e)) }
        })
    }

    pub fn show(&self, h: OverlayHandle) -> Result<()> {
        ovr!(self.ShowOverlay(h.0))
    }

    pub fn hide(&self, h: OverlayHandle) -> Result<()> {
        ovr!(self.HideOverlay(h.0))
    }

    pub fn is_visible(&self, h: OverlayHandle) -> Result<bool> {
        Ok(ov!(self.IsOverlayVisible(h.0)))
    }

    pub fn set_flag(&self, h: OverlayHandle, flag: sys::VROverlayFlags, on: bool) -> Result<()> {
        ovr!(self.SetOverlayFlag(h.0, flag, on))
    }

    /// All flags as a bit set of `VROverlayFlags` values.
    pub fn flags(&self, h: OverlayHandle) -> Result<u32> {
        let mut f = 0;
        ovr!(self.GetOverlayFlags(h.0, &mut f))?;
        Ok(f)
    }

    /// Width in meters; height follows the texture's aspect ratio.
    pub fn set_width(&self, h: OverlayHandle, meters: f32) -> Result<()> {
        ovr!(self.SetOverlayWidthInMeters(h.0, meters))
    }

    pub fn set_alpha(&self, h: OverlayHandle, alpha: f32) -> Result<()> {
        ovr!(self.SetOverlayAlpha(h.0, alpha))
    }

    /// Tint multiplied with the texture, each channel 0..=1.
    pub fn set_color(&self, h: OverlayHandle, r: f32, g: f32, b: f32) -> Result<()> {
        ovr!(self.SetOverlayColor(h.0, r, g, b))
    }

    /// 0 = flat, 1 = a full cylinder around the viewer.
    pub fn set_curvature(&self, h: OverlayHandle, curvature: f32) -> Result<()> {
        ovr!(self.SetOverlayCurvature(h.0, curvature))
    }

    /// Higher draws on top among overlays at the same depth.
    pub fn set_sort_order(&self, h: OverlayHandle, order: u32) -> Result<()> {
        ovr!(self.SetOverlaySortOrder(h.0, order))
    }

    pub fn set_texel_aspect(&self, h: OverlayHandle, aspect: f32) -> Result<()> {
        ovr!(self.SetOverlayTexelAspect(h.0, aspect))
    }

    /// `VROverlayInputMethod_Mouse` makes lasers send mouse events.
    pub fn set_input_method(&self, h: OverlayHandle, m: sys::VROverlayInputMethod) -> Result<()> {
        ovr!(self.SetOverlayInputMethod(h.0, m))
    }

    /// The coordinate range mouse events are reported in (usually the
    /// texture size in pixels).
    pub fn set_mouse_scale(&self, h: OverlayHandle, width: f32, height: f32) -> Result<()> {
        let v = sys::HmdVector2_t { v: [width, height] };
        ovr!(self.SetOverlayMouseScale(h.0, &v))
    }

    pub fn set_placement(&self, h: OverlayHandle, p: Placement) -> Result<()> {
        match p {
            Placement::Absolute(origin, m) => ovr!(self.SetOverlayTransformAbsolute(h.0, origin, &m)),
            Placement::Device(dev, m) => ovr!(self.SetOverlayTransformTrackedDeviceRelative(h.0, dev, &m)),
            Placement::Overlay(parent, m) => {
                use sys::legacy::v1_14_15 as old;
                let t = self.ctx.raw::<old::IVROverlay>()?;
                let m = old::HmdMatrix34_t { m: m.m };
                let e = call!(t, "IVROverlay_024", SetOverlayTransformOverlayRelative(h.0, parent.0, &m));
                if e == old::EVROverlayError::VROverlayError_None { Ok(()) } else { Err(Error::Overlay(sys::EVROverlayError(e.0))) }
            }
        }
    }

    /// The tracking-space transform of a point on the overlay, given in
    /// mouse-scale units.
    pub fn transform_for_coordinates(&self, h: OverlayHandle, origin: sys::ETrackingUniverseOrigin, x: f32, y: f32) -> Result<sys::HmdMatrix34_t> {
        let mut m = sys::HmdMatrix34_t::default();
        ovr!(self.GetTransformForOverlayCoordinates(h.0, origin, sys::HmdVector2_t { v: [x, y] }, &mut m))?;
        Ok(m)
    }

    /// Hand SteamVR a GPU texture to show.
    ///
    /// # Safety
    /// `tex.handle` must point at a live texture of `tex.eType` (for D3D11 an
    /// `ID3D11Texture2D*`, for Vulkan a `VRVulkanTextureData_t*`, ...).
    pub unsafe fn set_texture(&self, h: OverlayHandle, tex: &sys::Texture_t) -> Result<()> {
        ovr!(self.SetOverlayTexture(h.0, tex))
    }

    pub fn clear_texture(&self, h: OverlayHandle) -> Result<()> {
        ovr!(self.ClearOverlayTexture(h.0))
    }

    /// Show an image file (PNG etc.) instead of a GPU texture.
    pub fn set_from_file(&self, h: OverlayHandle, path: &std::path::Path) -> Result<()> {
        let p = cstring(&path.to_string_lossy())?;
        ovr!(self.SetOverlayFromFile(h.0, p.as_ptr()))
    }

    /// Limit where lasers hit the overlay, e.g. to its visible rectangles.
    pub fn set_intersection_mask(&self, h: OverlayHandle, mask: &mut [sys::VROverlayIntersectionMaskPrimitive_t]) -> Result<()> {
        ovr!(self.SetOverlayIntersectionMask(
            h.0,
            mask.as_mut_ptr(),
            mask.len() as u32,
            size_of::<sys::VROverlayIntersectionMaskPrimitive_t>() as u32
        ))
    }

    /// Ray-cast against an overlay; `None` if the ray misses.
    pub fn intersect(&self, h: OverlayHandle, params: &sys::VROverlayIntersectionParams_t) -> Result<Option<sys::VROverlayIntersectionResults_t>> {
        let mut r = sys::VROverlayIntersectionResults_t::default();
        let hit = ov!(self.ComputeOverlayIntersection(h.0, params, &mut r));
        Ok(hit.then_some(r))
    }

    /// Next queued event for one overlay (mouse, scroll, keyboard, ...).
    pub fn poll_event(&self, h: OverlayHandle) -> Result<Option<Event>> {
        let mut e = sys::VREvent_t::default();
        let got = ov!(self.PollNextOverlayEvent(h.0, &mut e, size_of::<sys::VREvent_t>() as u32));
        Ok(got.then_some(Event { raw: e }))
    }

    pub fn is_dashboard_visible(&self) -> Result<bool> {
        Ok(ov!(self.IsDashboardVisible()))
    }

    /// Whether this dashboard overlay is the selected tab.
    pub fn is_active_dashboard(&self, h: OverlayHandle) -> Result<bool> {
        Ok(ov!(self.IsActiveDashboardOverlay(h.0)))
    }

    /// Open the dashboard on the overlay with this key.
    pub fn show_dashboard(&self, key: &str) -> Result<()> {
        let k = cstring(key)?;
        ov!(self.ShowDashboard(k.as_ptr()));
        Ok(())
    }

    /// Haptic tick on the controller whose laser is on an overlay.
    pub fn trigger_laser_haptic(&self, h: OverlayHandle, duration_s: f32, frequency: f32, amplitude: f32) -> Result<()> {
        ovr!(self.TriggerLaserMouseHapticVibration(h.0, duration_s, frequency, amplitude))
    }

    /// Open SteamVR's keyboard for an overlay; text arrives as keyboard
    /// events on that overlay.
    pub fn show_keyboard(&self, h: OverlayHandle, description: &str, existing: &str, max_chars: u32, user_value: u64) -> Result<()> {
        let (d, x) = (cstring(description)?, cstring(existing)?);
        ovr!(self.ShowKeyboardForOverlay(
            h.0,
            sys::EGamepadTextInputMode::k_EGamepadTextInputModeNormal,
            sys::EGamepadTextInputLineMode::k_EGamepadTextInputLineModeSingleLine,
            0,
            d.as_ptr(),
            max_chars,
            x.as_ptr(),
            user_value
        ))
    }
}
