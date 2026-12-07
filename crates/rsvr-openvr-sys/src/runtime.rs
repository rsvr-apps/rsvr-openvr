//! Loading `openvr_api` and its exported entry points.

use crate::generated::{EVRApplicationType, EVRInitError, Interface};
use core::ffi::{CStr, c_char, c_void};
use core::ptr::NonNull;
use std::path::{Path, PathBuf};

/// `VR_InitInternal2(peError, eType, pStartupInfo) -> token`
pub type FnInitInternal2 = unsafe extern "C" fn(*mut EVRInitError, EVRApplicationType, *const c_char) -> u32;
/// `VR_InitInternal(peError, eType) -> token` (runtimes before `VR_InitInternal2`)
pub type FnInitInternal = unsafe extern "C" fn(*mut EVRInitError, EVRApplicationType) -> u32;
/// `VR_ShutdownInternal()`
pub type FnShutdownInternal = unsafe extern "C" fn();
/// `VR_IsHmdPresent()` / `VR_IsRuntimeInstalled()`
pub type FnBool = unsafe extern "C" fn() -> bool;
/// `VR_GetGenericInterface(pchInterfaceVersion, peError)`
pub type FnGetGenericInterface = unsafe extern "C" fn(*const c_char, *mut EVRInitError) -> *mut c_void;
/// `VR_IsInterfaceVersionValid(pchInterfaceVersion)`
pub type FnIsInterfaceVersionValid = unsafe extern "C" fn(*const c_char) -> bool;
/// `VR_GetVRInitErrorAsEnglishDescription(error)` / `..AsSymbol(error)`
pub type FnInitErrorString = unsafe extern "C" fn(EVRInitError) -> *const c_char;

/// The C entry points `openvr_api` exports. A test backend can supply its
/// own through [`Runtime::from_entry_points`].
#[derive(Copy, Clone)]
pub struct EntryPoints {
    pub init_internal2: Option<FnInitInternal2>,
    pub init_internal: Option<FnInitInternal>,
    pub shutdown_internal: FnShutdownInternal,
    pub is_hmd_present: FnBool,
    pub is_runtime_installed: FnBool,
    pub get_generic_interface: FnGetGenericInterface,
    pub is_interface_version_valid: Option<FnIsInterfaceVersionValid>,
    pub init_error_as_english: Option<FnInitErrorString>,
    pub init_error_as_symbol: Option<FnInitErrorString>,
}

/// Why `openvr_api` could not be loaded.
#[derive(Debug)]
pub enum LoadError {
    /// No loadable library: every place tried, with the reason each failed.
    NotFound(Vec<(PathBuf, String)>),
    /// The library loaded but lacks a required export.
    MissingSymbol(&'static str),
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LoadError::NotFound(tried) => {
                write!(f, "could not load {LIB_NAME} (is SteamVR installed?)")?;
                for (p, e) in tried {
                    write!(f, "; {}: {e}", p.display())?;
                }
                Ok(())
            }
            LoadError::MissingSymbol(s) => write!(f, "{LIB_NAME} lacks the export `{s}`"),
        }
    }
}

impl std::error::Error for LoadError {}

#[cfg(windows)]
pub const LIB_NAME: &str = "openvr_api.dll";
#[cfg(target_os = "macos")]
pub const LIB_NAME: &str = "libopenvr_api.dylib";
#[cfg(not(any(windows, target_os = "macos")))]
pub const LIB_NAME: &str = "libopenvr_api.so";

/// A loaded `openvr_api` (or a test backend standing in for it).
///
/// Loading does not start anything; [`Runtime::init`] connects to SteamVR.
pub struct Runtime {
    entry: EntryPoints,
    path: Option<PathBuf>,
    _lib: Option<libloading::Library>,
}

impl Runtime {
    /// Load `openvr_api`, looking where OpenVR apps conventionally ship it:
    ///
    /// 1. next to the executable,
    /// 2. the system library search path,
    /// 3. the installed SteamVR runtime, found the way OpenVR itself finds it
    ///    (`openvrpaths.vrpath` → `"runtime"` → `bin/<platform>/`).
    pub fn load() -> Result<Self, LoadError> {
        let mut tried = Vec::new();
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
            candidates.push(dir.join(LIB_NAME));
        }
        candidates.push(PathBuf::from(LIB_NAME));
        candidates.extend(runtime_dirs().iter().map(|d| runtime_lib(d)));
        for c in candidates {
            if c.components().count() > 1 && !c.exists() {
                tried.push((c, "not found".into()));
                continue;
            }
            match Self::load_from(&c) {
                Ok(rt) => return Ok(rt),
                Err(LoadError::NotFound(mut t)) => tried.append(&mut t),
                Err(e) => return Err(e),
            }
        }
        Err(LoadError::NotFound(tried))
    }

    /// Load `openvr_api` from an explicit path.
    pub fn load_from(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let path = path.as_ref();
        // SAFETY: openvr_api's initialisers have no preconditions.
        let lib = unsafe { libloading::Library::new(path) }.map_err(|e| LoadError::NotFound(vec![(path.to_path_buf(), e.to_string())]))?;
        let entry = {
            fn opt<T: Copy>(lib: &libloading::Library, name: &[u8]) -> Option<T> {
                // SAFETY: caller picks T to match the export.
                unsafe { lib.get::<T>(name).ok().map(|s| *s) }
            }
            fn req<T: Copy>(lib: &libloading::Library, name: &'static str) -> Result<T, LoadError> {
                let z = format!("{name}\0");
                // SAFETY: caller picks T to match the export.
                unsafe { lib.get::<T>(z.as_bytes()).map(|s| *s).map_err(|_| LoadError::MissingSymbol(name)) }
            }
            EntryPoints {
                init_internal2: opt(&lib, b"VR_InitInternal2\0"),
                init_internal: opt(&lib, b"VR_InitInternal\0"),
                shutdown_internal: req(&lib, "VR_ShutdownInternal")?,
                is_hmd_present: req(&lib, "VR_IsHmdPresent")?,
                is_runtime_installed: req(&lib, "VR_IsRuntimeInstalled")?,
                get_generic_interface: req(&lib, "VR_GetGenericInterface")?,
                is_interface_version_valid: opt(&lib, b"VR_IsInterfaceVersionValid\0"),
                init_error_as_english: opt(&lib, b"VR_GetVRInitErrorAsEnglishDescription\0"),
                init_error_as_symbol: opt(&lib, b"VR_GetVRInitErrorAsSymbol\0"),
            }
        };
        if entry.init_internal2.is_none() && entry.init_internal.is_none() {
            return Err(LoadError::MissingSymbol("VR_InitInternal2"));
        }
        Ok(Self { entry, path: Some(path.to_path_buf()), _lib: Some(lib) })
    }

    /// Wrap entry points that are not from a loaded library (test backends).
    ///
    /// # Safety
    /// The functions must behave like openvr_api's: function tables they
    /// return must have the layout of the generated `*_FnTable` types and
    /// stay valid until `shutdown_internal` is called.
    pub unsafe fn from_entry_points(entry: EntryPoints) -> Self {
        Self { entry, path: None, _lib: None }
    }

    /// Where the library was loaded from; `None` for a test backend.
    pub fn library_path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn entry_points(&self) -> &EntryPoints {
        &self.entry
    }

    /// Whether a VR runtime (SteamVR) is installed. Cheap; no connection.
    pub fn is_runtime_installed(&self) -> bool {
        // SAFETY: no preconditions.
        unsafe { (self.entry.is_runtime_installed)() }
    }

    /// Whether a headset is connected. Cheap; no connection.
    pub fn is_hmd_present(&self) -> bool {
        // SAFETY: no preconditions.
        unsafe { (self.entry.is_hmd_present)() }
    }

    /// Connect to the runtime (`VR_InitInternal2`). Returns the init token.
    ///
    /// # Safety
    /// OpenVR is process-global: at most one init without a matching
    /// [`Runtime::shutdown`], and no function table used after shutdown.
    pub unsafe fn init(&self, app_type: EVRApplicationType, startup_info: Option<&CStr>) -> Result<u32, EVRInitError> {
        let mut err = EVRInitError::VRInitError_None;
        // SAFETY: per the caller's contract.
        let token = unsafe {
            match (self.entry.init_internal2, self.entry.init_internal) {
                (Some(f), _) => f(&mut err, app_type, startup_info.map_or(core::ptr::null(), CStr::as_ptr)),
                (None, Some(f)) => f(&mut err, app_type),
                (None, None) => unreachable!("checked in load_from"),
            }
        };
        if err == EVRInitError::VRInitError_None { Ok(token) } else { Err(err) }
    }

    /// Disconnect from the runtime (`VR_ShutdownInternal`).
    ///
    /// # Safety
    /// No function table fetched before may be used afterwards.
    pub unsafe fn shutdown(&self) {
        // SAFETY: per the caller's contract.
        unsafe { (self.entry.shutdown_internal)() }
    }

    /// `VR_GetGenericInterface` by name, e.g. `c"FnTable:IVRSystem_026"`.
    ///
    /// # Safety
    /// Only valid between [`Runtime::init`] and [`Runtime::shutdown`].
    pub unsafe fn generic_interface(&self, name: &CStr) -> Result<NonNull<c_void>, EVRInitError> {
        let mut err = EVRInitError::VRInitError_None;
        // SAFETY: per the caller's contract.
        let p = unsafe { (self.entry.get_generic_interface)(name.as_ptr(), &mut err) };
        match NonNull::new(p) {
            Some(p) if err == EVRInitError::VRInitError_None => Ok(p),
            _ if err == EVRInitError::VRInitError_None => Err(EVRInitError::VRInitError_Init_InterfaceNotFound),
            _ => Err(err),
        }
    }

    /// The function table of interface `I` (e.g. `IVRSystem`).
    ///
    /// # Safety
    /// As [`Runtime::generic_interface`]; the table is valid until shutdown.
    pub unsafe fn fn_table<I: Interface>(&self) -> Result<NonNull<I::FnTable>, EVRInitError> {
        // SAFETY: per the caller's contract.
        unsafe { self.generic_interface(I::FN_TABLE).map(NonNull::cast) }
    }

    /// Whether the running runtime supports an interface version, e.g.
    /// `IVROverlay::VERSION`. `None` if the library can't tell.
    pub fn is_interface_version_valid(&self, version: &CStr) -> Option<bool> {
        // SAFETY: no preconditions beyond a valid C string.
        self.entry.is_interface_version_valid.map(|f| unsafe { f(version.as_ptr()) })
    }

    /// SteamVR's English description of an init error.
    pub fn init_error_description(&self, e: EVRInitError) -> Option<String> {
        // SAFETY: returns a static string or null.
        self.entry.init_error_as_english.and_then(|f| unsafe { cstr_to_string(f(e)) })
    }

    /// SteamVR's symbol name for an init error (`VRInitError_Init_HmdNotFound`).
    pub fn init_error_symbol(&self, e: EVRInitError) -> Option<String> {
        // SAFETY: returns a static string or null.
        self.entry.init_error_as_symbol.and_then(|f| unsafe { cstr_to_string(f(e)) })
    }
}

unsafe fn cstr_to_string(p: *const c_char) -> Option<String> {
    // SAFETY: caller passes null or a valid C string.
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}

/// Where OpenVR keeps `openvrpaths.vrpath`.
fn vrpath_files() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    #[cfg(windows)]
    let dirs = vec![env("LOCALAPPDATA").map(|b| b.join("openvr"))];
    #[cfg(not(windows))]
    let dirs = vec![
        env("XDG_CONFIG_HOME").map(|b| b.join("openvr")),
        env("HOME").map(|h| h.join(".config").join("openvr")),
        env("HOME").map(|h| h.join(".openvr")),
    ];
    dirs.into_iter().flatten().map(|d| d.join("openvrpaths.vrpath")).collect()
}

/// Runtime roots listed in `openvrpaths.vrpath`, first entry first.
pub fn runtime_dirs() -> Vec<PathBuf> {
    vrpath_files().into_iter().filter_map(|f| std::fs::read_to_string(f).ok()).flat_map(|t| parse_runtime_paths(&t)).collect()
}

fn runtime_lib(root: &Path) -> PathBuf {
    let platform = if cfg!(windows) {
        if cfg!(target_pointer_width = "64") { "win64" } else { "win32" }
    } else if cfg!(target_os = "macos") {
        "osx32"
    } else if cfg!(target_arch = "aarch64") {
        "linuxarm64"
    } else {
        "linux64"
    };
    root.join("bin").join(platform).join(LIB_NAME)
}

/// The `"runtime": [ ... ]` string array of a vrpath file.
fn parse_runtime_paths(json: &str) -> Vec<PathBuf> {
    let Some(k) = json.find("\"runtime\"") else { return Vec::new() };
    let rest = &json[k..];
    let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) else { return Vec::new() };
    if close < open {
        return Vec::new();
    }
    rest[open + 1..close].split('"').skip(1).step_by(2).map(|s| PathBuf::from(s.replace("\\\\", "\\"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vrpath_runtime_list() {
        let j = r#"{ "config" : [ "C:\\Steam\\config" ], "runtime" : [ "C:\\Program Files (x86)\\Steam\\steamapps\\common\\SteamVR", "D:\\vr" ], "version" : 1 }"#;
        assert_eq!(
            parse_runtime_paths(j),
            vec![PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\SteamVR"), PathBuf::from(r"D:\vr")]
        );
        assert!(parse_runtime_paths("{}").is_empty());
    }

    #[test]
    fn enum_names_and_unknown_values() {
        assert_eq!(EVRInitError::VRInitError_None.name(), Some("VRInitError_None"));
        assert_eq!(format!("{:?}", EVRInitError(123456)), "EVRInitError(123456)");
        assert_eq!(format!("{:?}", crate::ETrackedDeviceClass::TrackedDeviceClass_HMD), "ETrackedDeviceClass::TrackedDeviceClass_HMD");
    }

    #[test]
    fn interface_names() {
        use crate::IVRSystem;
        assert!(IVRSystem::FN_TABLE.to_str().unwrap().starts_with("FnTable:IVRSystem_"));
        assert_eq!(&IVRSystem::FN_TABLE.to_bytes()[8..], IVRSystem::VERSION.to_bytes());
        assert_eq!(crate::IVRSystem_Version, IVRSystem::VERSION);
    }
}
