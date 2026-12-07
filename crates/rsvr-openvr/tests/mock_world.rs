//! The safe API against the fake runtime: every wrapped interface, end to end
//! through the real C function-table calls.

use rsvr_openvr::mock::{MockDevice, MockPlacement, MockRuntime, Prop, Setting};
use rsvr_openvr::sys::{self, EVREventType as Ev, ETrackedDeviceProperty as P};
use rsvr_openvr::{AppType, Context, Error, HMD, Placement, math};

fn world() -> MockRuntime {
    let m = MockRuntime::new();
    m.with(|s| {
        s.devices.push(MockDevice::hmd("Index").with_prop(P::Prop_DisplayFrequency_Float, Prop::Float(144.0)));
        s.devices.push(MockDevice::controller("Knuckles", sys::ETrackedControllerRole::TrackedControllerRole_LeftHand));
        s.devices.push(MockDevice::controller("Knuckles", sys::ETrackedControllerRole::TrackedControllerRole_RightHand));
        s.devices.push(MockDevice::tracker("Vive Tracker 3.0").with_prop(P::Prop_DeviceBatteryPercentage_Float, Prop::Float(0.8)));
    });
    m
}

#[test]
fn init_records_app_type_and_shuts_down() {
    let m = world();
    {
        let _vr = Context::init_with(m.runtime(), AppType::Overlay).unwrap();
        assert_eq!(m.with(|s| s.app_type), Some(sys::EVRApplicationType::VRApplication_Overlay));
        assert!(matches!(Context::init_with(m.runtime(), AppType::Overlay), Err(Error::AlreadyInitialized)));
    }
    assert_eq!(m.with(|s| s.app_type), None);
    assert_eq!(m.with(|s| *s.calls.last().unwrap()), "VR_ShutdownInternal");
}

#[test]
fn init_error_has_a_hint() {
    let m = world();
    m.with(|s| s.init_error = Some(sys::EVRInitError::VRInitError_Init_NoServerForBackgroundApp));
    let e = Context::init_with(m.runtime(), AppType::Background).err().unwrap();
    assert!(matches!(e, Error::Init(sys::EVRInitError::VRInitError_Init_NoServerForBackgroundApp)));
    assert!(e.to_string().contains("VRInitError_Init_NoServerForBackgroundApp"), "{e}");
    // The failed init must not leave the process "initialized".
    m.with(|s| s.init_error = None);
    Context::init_with(m.runtime(), AppType::Background).unwrap();
}

#[test]
fn devices_and_properties() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Background).unwrap();
    let sys_ = vr.system().unwrap();
    let devs = sys_.devices().unwrap();
    assert_eq!(devs.len(), 4);
    assert_eq!(devs[0], (HMD, sys::ETrackedDeviceClass::TrackedDeviceClass_HMD));
    assert_eq!(sys_.string_property(HMD, P::Prop_ModelNumber_String).unwrap(), "Index");
    assert_eq!(sys_.float_property(HMD, P::Prop_DisplayFrequency_Float).unwrap(), 144.0);
    assert_eq!(sys_.float_property(3, P::Prop_DeviceBatteryPercentage_Float).unwrap(), 0.8);
    // Wrong type and missing property keep OpenVR's error codes.
    assert!(matches!(sys_.bool_property(HMD, P::Prop_DisplayFrequency_Float), Err(Error::Property(sys::ETrackedPropertyError::TrackedProp_WrongDataType))));
    assert!(matches!(sys_.string_property(9, P::Prop_ModelNumber_String), Err(Error::Property(sys::ETrackedPropertyError::TrackedProp_InvalidDevice))));
    // Long strings take the retry path (> 256 bytes).
    let long = "x".repeat(1000);
    m.with(|s| s.devices[0].props.insert(P::Prop_ManufacturerName_String.0, Prop::String(long.clone())));
    assert_eq!(sys_.string_property(HMD, P::Prop_ManufacturerName_String).unwrap(), long);

    assert_eq!(sys_.device_for_role(sys::ETrackedControllerRole::TrackedControllerRole_RightHand).unwrap(), Some(2));
    assert_eq!(sys_.device_for_role(sys::ETrackedControllerRole::TrackedControllerRole_Treadmill).unwrap(), None);
    let poses = sys_.device_poses(sys::ETrackingUniverseOrigin::TrackingUniverseStanding, 0.0).unwrap();
    assert!(poses[0].bPoseIsValid && !poses[5].bPoseIsValid);
    assert_eq!(math::position(&poses[0].mDeviceToAbsoluteTracking), [0.0, 1.7, 0.0]);
}

#[test]
fn overlays_end_to_end() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Overlay).unwrap();
    let ov = vr.overlay().unwrap();
    let h = ov.create("test.panel", "Panel").unwrap();
    assert!(matches!(ov.create("test.panel", "Again"), Err(Error::Overlay(sys::EVROverlayError::VROverlayError_KeyInUse))));
    assert_eq!(ov.find("test.panel").unwrap(), Some(h));
    assert_eq!(ov.find("nope").unwrap(), None);
    assert_eq!(ov.key(h).unwrap(), "test.panel");

    ov.set_width(h, 0.4).unwrap();
    ov.set_curvature(h, 0.1).unwrap();
    ov.set_flag(h, sys::VROverlayFlags::VROverlayFlags_SendVRSmoothScrollEvents, true).unwrap();
    ov.set_input_method(h, sys::VROverlayInputMethod::VROverlayInputMethod_Mouse).unwrap();
    ov.set_mouse_scale(h, 1280.0, 720.0).unwrap();
    ov.set_placement(h, Placement::Device(1, math::translation(0.0, 0.05, -0.1))).unwrap();
    ov.show(h).unwrap();
    assert!(ov.is_visible(h).unwrap());
    assert_eq!(ov.flags(h).unwrap(), sys::VROverlayFlags::VROverlayFlags_SendVRSmoothScrollEvents.0 as u32);
    assert!(matches!(ov.set_width(h, -1.0), Err(Error::Overlay(sys::EVROverlayError::VROverlayError_InvalidParameter))));

    let child = ov.create("test.child", "Child").unwrap();
    ov.set_placement(child, Placement::Overlay(h, math::translation(0.3, 0.0, 0.0))).unwrap();

    m.with(|s| {
        let o = s.overlay_by_key("test.panel").unwrap();
        assert_eq!((o.width, o.curvature, o.mouse_scale), (0.4, 0.1, [1280.0, 720.0]));
        assert!(matches!(o.placement, MockPlacement::Device(1, _)));
        assert!(matches!(s.overlay_by_key("test.child").unwrap().placement, MockPlacement::Overlay(p, _) if p == h.0));
        s.push_mouse(h.0, Ev::VREvent_MouseButtonDown, 100.0, 620.0, 1);
        s.push_scroll(h.0, 0.0, -0.5);
        s.push_keyboard_text(h.0, "hé");
    });
    let e = ov.poll_event(h).unwrap().unwrap();
    assert_eq!(e.kind(), Ev::VREvent_MouseButtonDown);
    let mouse = e.mouse().unwrap();
    assert_eq!((mouse.x, mouse.y, mouse.button), (100.0, 620.0, 1));
    assert!(e.scroll().is_none());
    assert_eq!(ov.poll_event(h).unwrap().unwrap().scroll().unwrap().ydelta, -0.5);
    assert_eq!(ov.poll_event(h).unwrap().unwrap().keyboard_text().unwrap(), "hé");
    assert!(ov.poll_event(h).unwrap().is_none());

    ov.destroy(h).unwrap();
    assert!(matches!(ov.show(h), Err(Error::Overlay(sys::EVROverlayError::VROverlayError_InvalidHandle))));
}

#[test]
fn dashboard() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Overlay).unwrap();
    let ov = vr.overlay().unwrap();
    let (main, thumb) = ov.create_dashboard("test.dash", "Dash").unwrap();
    assert_ne!(main, thumb);
    assert!(!ov.is_dashboard_visible().unwrap());
    ov.show_dashboard("test.dash").unwrap();
    assert!(ov.is_dashboard_visible().unwrap() && ov.is_active_dashboard(main).unwrap());
    assert!(!vr.system().unwrap().is_input_available().unwrap());
}

#[test]
fn settings_round_trip() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Utility).unwrap();
    let st = vr.settings().unwrap();
    st.set_float("steamvr", "renderTargetMultiplier", 1.5).unwrap();
    st.set_string("app.test", "name", "hello").unwrap();
    st.set_bool("app.test", "on", true).unwrap();
    assert_eq!(st.float("steamvr", "renderTargetMultiplier").unwrap(), 1.5);
    assert_eq!(st.string("app.test", "name").unwrap(), "hello");
    assert!(matches!(st.int32("app.test", "missing"), Err(Error::Settings(sys::EVRSettingsError::VRSettingsError_UnsetSettingHasNoDefault))));
    st.remove_section("app.test").unwrap();
    assert!(st.bool("app.test", "on").is_err());
    assert_eq!(m.with(|s| s.settings.get(&("steamvr".into(), "renderTargetMultiplier".into())).cloned()), Some(Setting::Float(1.5)));
}

#[test]
fn playspace_move_via_working_copy() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Utility).unwrap();
    let setup = vr.chaperone_setup().unwrap();
    setup.revert_working_copy().unwrap();
    let mut pose = setup.working_standing_zero_pose().unwrap().unwrap();
    pose.m[0][3] += 0.5;
    setup.set_working_standing_zero_pose(&pose).unwrap();
    // Not live until committed.
    assert_eq!(m.with(|s| s.live.standing_zero_to_raw[0][3]), 0.0);
    setup.commit(sys::EChaperoneConfigFile::EChaperoneConfigFile_Live).unwrap();
    assert_eq!(m.with(|s| (s.live.standing_zero_to_raw[0][3], s.commits)), (0.5, 1));
    // The system sees the move, and an event announces it.
    let raw_to_standing = vr.system().unwrap().raw_zero_to_standing().unwrap();
    assert_eq!(math::position(&raw_to_standing), [-0.5, 0.0, 0.0]);
    assert_eq!(vr.system().unwrap().poll_event().unwrap().unwrap().kind(), Ev::VREvent_ChaperoneUniverseHasChanged);

    let bounds = setup.working_collision_bounds().unwrap();
    assert_eq!(bounds.len(), 4);
    let mut fewer = bounds[..2].to_vec();
    setup.set_working_collision_bounds(&mut fewer).unwrap();
    assert_eq!(setup.working_collision_bounds().unwrap().len(), 2);
    setup.set_working_play_area_size(3.0, 2.0).unwrap();
    setup.show_preview().unwrap();
    assert!(m.with(|s| s.preview_shown));

    let chap = vr.chaperone().unwrap();
    assert_eq!(chap.play_area_size().unwrap(), Some((2.0, 1.5)));
    assert_eq!(chap.calibration_state().unwrap(), sys::ChaperoneCalibrationState::ChaperoneCalibrationState_OK);
}

#[test]
fn recenter() {
    let m = world();
    m.with(|s| s.devices[0].pose = math::mul(&math::translation(1.0, 1.7, 2.0), &math::yaw(0.5)));
    let vr = Context::init_with(m.runtime(), AppType::Utility).unwrap();
    vr.chaperone().unwrap().reset_zero_pose(sys::ETrackingUniverseOrigin::TrackingUniverseStanding).unwrap();
    let z = m.with(|s| s.live.standing_zero_to_raw);
    assert!((z[0][3] - 1.0).abs() < 1e-5 && (z[1][3]).abs() < 1e-5 && (z[2][3] - 2.0).abs() < 1e-5);
}

#[test]
fn applications() {
    let m = world();
    m.with(|s| s.installed_apps.push("rsvr.test".into()));
    let vr = Context::init_with(m.runtime(), AppType::Overlay).unwrap();
    let apps = vr.applications().unwrap();
    apps.add_manifest("C:/apps/test.vrmanifest".as_ref(), false).unwrap();
    assert!(apps.is_installed("rsvr.test").unwrap());
    apps.set_auto_launch("rsvr.test", true).unwrap();
    assert!(apps.auto_launch("rsvr.test").unwrap());
    assert!(matches!(apps.set_auto_launch("other", true), Err(Error::Application(sys::EVRApplicationError::VRApplicationError_UnknownApplication))));
    apps.identify(4242, "rsvr.test").unwrap();
    assert_eq!(apps.key_for_process(4242).unwrap().as_deref(), Some("rsvr.test"));
    assert_eq!(apps.key_for_process(1).unwrap(), None);
}

#[test]
fn unimplemented_methods_say_which() {
    let m = world();
    let vr = Context::init_with(m.runtime(), AppType::Overlay).unwrap();
    match vr.overlay().unwrap().set_alpha(rsvr_openvr::OverlayHandle(1), 0.5) {
        Ok(()) | Err(Error::Overlay(_)) => {}
        Err(e) => panic!("{e}"),
    }
    let e = vr.system().unwrap().recommended_render_size().err().unwrap();
    assert_eq!(e.to_string(), "IVRSystem::GetRecommendedRenderTargetSize is not implemented by this runtime");
    assert!(matches!(vr.input(), Err(Error::InterfaceUnavailable { .. })));
}
