use crate::sys::{self, EVREventType as T};

/// One OpenVR event (`VREvent_t`) with typed accessors for its payload.
///
/// The payload is a C union whose meaning depends on [`Event::kind`]; the
/// accessors check the kind first. [`Event::raw`] has everything else.
#[derive(Copy, Clone)]
pub struct Event {
    pub raw: sys::VREvent_t,
}

impl Event {
    pub fn kind(&self) -> T {
        T(self.raw.eventType as i32)
    }

    /// The device the event concerns (meaning varies by kind).
    pub fn device(&self) -> sys::TrackedDeviceIndex_t {
        self.raw.trackedDeviceIndex
    }

    /// How long ago the event happened.
    pub fn age_seconds(&self) -> f32 {
        self.raw.eventAgeSeconds
    }

    fn data(&self) -> sys::VREvent_Data_t {
        // By value: VREvent_t is packed on Linux, so no references into it.
        self.raw.data
    }

    /// Laser mouse move / button down / button up on an overlay. `x`, `y`
    /// are in the overlay's mouse-scale units with y up from the bottom.
    pub fn mouse(&self) -> Option<sys::VREvent_Mouse_t> {
        // SAFETY: the kind says this union member is the live one.
        matches!(self.kind(), T::VREvent_MouseMove | T::VREvent_MouseButtonDown | T::VREvent_MouseButtonUp).then(|| unsafe { self.data().mouse })
    }

    pub fn scroll(&self) -> Option<sys::VREvent_Scroll_t> {
        // SAFETY: as above.
        matches!(self.kind(), T::VREvent_ScrollDiscrete | T::VREvent_ScrollSmooth).then(|| unsafe { self.data().scroll })
    }

    /// SteamVR keyboard input (`cNewInput` is up to 8 UTF-8 bytes).
    pub fn keyboard(&self) -> Option<sys::VREvent_Keyboard_t> {
        // SAFETY: as above.
        matches!(self.kind(), T::VREvent_KeyboardCharInput | T::VREvent_KeyboardDone | T::VREvent_KeyboardClosed | T::VREvent_KeyboardClosed_Global)
            .then(|| unsafe { self.data().keyboard })
    }

    /// The typed text of a `VREvent_KeyboardCharInput` event.
    pub fn keyboard_text(&self) -> Option<String> {
        let k = self.keyboard()?;
        let bytes: Vec<u8> = k.cNewInput.iter().take_while(|c| **c != 0).map(|c| *c as u8).collect();
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn property(&self) -> Option<sys::VREvent_Property_t> {
        // SAFETY: as above.
        (self.kind() == T::VREvent_PropertyChanged).then(|| unsafe { self.data().property })
    }

    /// Process events: quit requests, scene app changes.
    pub fn process(&self) -> Option<sys::VREvent_Process_t> {
        // SAFETY: as above.
        matches!(self.kind(), T::VREvent_Quit | T::VREvent_SceneApplicationChanged | T::VREvent_QuitAcknowledged).then(|| unsafe { self.data().process })
    }
}

impl core::fmt::Debug for Event {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Event").field("kind", &self.kind()).field("device", &self.device()).field("age_seconds", &self.age_seconds()).finish()
    }
}
