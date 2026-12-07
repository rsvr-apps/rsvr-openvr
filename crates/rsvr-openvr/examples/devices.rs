//! List tracked devices. Connects as a Background app, so it never starts
//! SteamVR: with SteamVR off it just reports that.
//!
//! cargo run -p rsvr-openvr --example devices

use rsvr_openvr::sys::{self, ETrackedDeviceProperty as P};
use rsvr_openvr::{AppType, Context};

fn main() {
    let rt = match sys::Runtime::load() {
        Ok(rt) => rt,
        Err(e) => return eprintln!("{e}"),
    };
    println!("openvr_api: {}", rt.library_path().map_or("?".into(), |p| p.display().to_string()));
    println!("runtime installed: {}, headset present: {}", rt.is_runtime_installed(), rt.is_hmd_present());
    let vr = match Context::init_with(rt, AppType::Background) {
        Ok(vr) => vr,
        Err(e) => return println!("not connected: {e}"),
    };
    // Only meaningful once connected.
    println!("IVROverlay_024 still served: {:?}", vr.runtime().is_interface_version_valid(sys::legacy::v1_14_15::IVROverlay_Version));
    let system = vr.system().expect("IVRSystem");
    for (i, class) in system.devices().expect("devices") {
        let model = system.get_string_tracked_device_property(i, P::Prop_ModelNumber_String).unwrap_or_default();
        let tracking = system.get_string_tracked_device_property(i, P::Prop_TrackingSystemName_String).unwrap_or_default();
        let battery = system.get_float_tracked_device_property(i, P::Prop_DeviceBatteryPercentage_Float).map(|b| format!(" battery {:.0}%", b * 100.0)).unwrap_or_default();
        println!("{i:2} {:<40} {model} ({tracking}){battery}", format!("{class:?}"));
    }
    if let Ok(Some((x, z))) = vr.chaperone().and_then(|c| c.get_play_area_size()) {
        println!("play area: {x:.2} x {z:.2} m");
    }
}
