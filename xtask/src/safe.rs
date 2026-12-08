//! Generates the safe layer (`crates/rsvr-openvr/src/api/*.rs`) and the
//! Markdown API reference (`docs/api/`) from the same SDK model.
//!
//! Every method of every interface gets a wrapper. Mapping rules:
//!
//! | C parameter                                   | Rust                        |
//! |-----------------------------------------------|-----------------------------|
//! | value (`uint32_t`, enum, handle, struct)      | same type                   |
//! | `const char *`                                | `&str`                      |
//! | `const T *`                                   | `&T`                        |
//! | `T *` (scalar/struct/enum)                    | returned                    |
//! | `char *` + size, annotated `out_string`       | returned `String`           |
//! | `T *` + count, annotated `array_count`        | `&[T]` / `&mut [T]`         |
//! | `T *` + `uint32_t *count`, `out_array_count`  | returned `Vec<T>`           |
//! | struct-size argument after a struct pointer   | filled with `size_of`       |
//! | `E*Error *` out-parameter                     | `Err(..)`                   |
//! | `void *`, `char *`, API objects, `T **`       | kept raw; method is `unsafe`|
//!
//! | C return                         | Rust                                   |
//! |----------------------------------|----------------------------------------|
//! | error enum                       | `Result<outputs>`                      |
//! | `bool` with outputs              | `Option<outputs>` (`false` = `None`)   |
//! | `uint32_t` with an out-string    | the string (the number is its size)    |
//! | `const char *`                   | `String`                               |
//! | anything else                    | first element of the outputs           |

use super::*;

#[derive(Clone)]
enum Kind {
    /// Passed through as-is.
    Value(String),
    /// `&str` (or `Option<&str>` when nullable).
    Str { nullable: bool },
    /// `&T`.
    Ref(String),
    /// Returned.
    Out(String),
    /// Returned as `String`; the next parameter is the buffer size.
    OutString,
    /// `&[T]` or `&mut [T]`; `count` names the count parameter.
    Slice { elem: String, mutable: bool, count: String },
    /// Returned `Vec<T>` via a two-call count query.
    OutVec { elem: String, count: String },
    /// Error out-parameter.
    ErrOut(String),
    /// `size_of::<T>()`.
    SizeOf(String),
    /// Filled from another parameter (count of a slice, size of a buffer).
    Filled,
    /// Raw pointer; makes the method `unsafe`.
    Raw(String),
}

struct P {
    c_name: String,
    name: String,
    kind: Kind,
}

/// Parameters the JSON doesn't annotate but which are arrays.
/// (class, method, pointer param) → (count param, element-size param)
const SLICE_OVERRIDES: &[(&str, &str, &str, &str, Option<&str>)] = &[
    ("IVROverlay", "SetOverlayIntersectionMask", "pMaskPrimitives", "unNumMaskPrimitives", Some("unPrimitiveSize")),
    ("IVRChaperone", "GetBoundsColor", "pOutputColorArray", "nNumOutputColors", None),
    ("IVRProperties", "ReadPropertyBatch", "pBatch", "unBatchEntryCount", None),
    ("IVRProperties", "WritePropertyBatch", "pBatch", "unBatchEntryCount", None),
    ("IVRPaths", "ReadPathBatch", "pBatch", "unBatchEntryCount", None),
    ("IVRPaths", "WritePathBatch", "pBatch", "unBatchEntryCount", None),
];

/// `const char *` parameters Valve documents as optional (NULL allowed).
const NULLABLE: &[(&str, &str, &str)] = &[
    ("IVRInput", "OpenBindingUI", "pchAppKey"),
    ("IVROverlay", "ShowMessageOverlay", "pchButton1Text"),
    ("IVROverlay", "ShowMessageOverlay", "pchButton2Text"),
    ("IVROverlay", "ShowMessageOverlay", "pchButton3Text"),
    ("IVROverlay", "ShowDashboard", "pchOverlayToShow"),
    ("IVRApplications", "LaunchInternalProcess", "pchWorkingDirectory"),
];

/// Hungarian prefixes stripped from parameter names.
const PREFIXES: &[&str] = &["pmat", "pvec", "pvr", "ppv", "pgl", "uncb", "cch", "pch", "pun", "pul", "pfl", "pn", "pf", "pb", "pe", "pv", "pp", "ps", "un", "ul", "fl", "uc", "us", "ub", "n", "f", "b", "e", "p", "u", "c", "h", "i"];

fn snake(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &c) in cs.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev_lower = i > 0 && (cs[i - 1].is_ascii_lowercase() || cs[i - 1].is_ascii_digit());
            let next_lower = cs.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let prev_upper = i > 0 && cs[i - 1].is_ascii_uppercase();
            if i > 0 && !out.ends_with('_') && (prev_lower || (prev_upper && next_lower)) {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out.replace("__", "_")
}

fn param_name(c: &str) -> String {
    for p in PREFIXES {
        if let Some(rest) = c.strip_prefix(p)
            && rest.chars().next().is_some_and(|ch| ch.is_ascii_uppercase())
        {
            return snake(rest);
        }
    }
    snake(c)
}

struct CType {
    base: String,
    ptr: usize,
    pointee_const: bool,
    raw_base: bool,
}

fn parse(ctype: &str, typedef_enum: &HashMap<String, String>) -> CType {
    let t = ctype.trim();
    let ptr = t.matches('*').count();
    let first = t.split('*').next().unwrap();
    let pointee_const = first.contains("const ");
    let raw_base = first.contains("class ") || first.contains("void") || OPAQUE.iter().any(|o| first.contains(o));
    let mut b = first.to_string();
    for kw in ["const ", "struct ", "enum ", "class ", "union "] {
        b = b.replace(kw, "");
    }
    let b = base_type(b.trim());
    let base = typedef_enum.get(&b).cloned().unwrap_or(b);
    CType { base, ptr, pointee_const, raw_base }
}

pub(crate) struct Generated {
    pub code: String,
    pub docs: Vec<(String, String)>,
    pub index: Vec<(String, String, usize, usize)>,
}

/// Interface name → wrapper type name.
pub(crate) fn wrapper_name(class: &str) -> String {
    match class.trim_start_matches("IVR") {
        "Debug" => "VrDebug".into(),
        "IOBuffer" => "IoBuffer".into(),
        "IPCResourceManagerClient" => "IpcResourceManagerClient".into(),
        other => other.into(),
    }
}

pub(crate) fn accessor_name(class: &str) -> String {
    match wrapper_name(class).as_str() {
        "VrDebug" => "vr_debug".into(),
        w => snake(w),
    }
}

/// Error enum → `Error` variant name.
pub(crate) fn error_variant(e: &str) -> String {
    let s = e.strip_prefix("EVR").or_else(|| e.strip_prefix('E')).unwrap_or(e);
    s.strip_suffix("Error").unwrap_or(s).to_string()
}

pub(crate) fn generate(sdk: &Sdk, module: Option<&str>) -> Generated {
    let mut consts: HashMap<String, String> = HashMap::new();
    for (n, _, v) in &sdk.consts {
        consts.insert(n.clone(), v.clone());
    }
    let error_enums: HashSet<String> = sdk.enums.iter().map(|(n, _)| n.clone()).filter(|n| n.ends_with("Error")).collect();
    let mut typedef_enum = HashMap::new();
    for (name, ty) in &sdk.typedefs {
        if let Some(e) = ty.strip_prefix("enum ") {
            typedef_enum.insert(name.clone(), strip_vr(e));
        }
    }
    let mut struct_names: HashSet<String> = sdk.structs.iter().map(|s| s.name.clone()).collect();
    // Typedefs of structs (VRControllerState_t = struct VRControllerState001_t).
    for (name, ty) in &sdk.typedefs {
        if let Some(s) = ty.strip_prefix("struct ")
            && struct_names.contains(&strip_vr(s.trim()))
        {
            struct_names.insert(name.clone());
        }
    }
    let versions: HashMap<String, String> = sdk
        .consts
        .iter()
        .filter(|(n, _, _)| n.ends_with("_Version") && n.starts_with("IVR"))
        .map(|(n, _, v)| (n.trim_end_matches("_Version").to_string(), v.clone()))
        .collect();
    let sys_path = match module {
        None => "crate::sys".to_string(),
        Some(m) => format!("crate::sys::legacy::{m}"),
    };

    let mut code = String::new();
    writeln!(code, "// @generated by `cargo xtask gen` from sdk/ (OpenVR SDK {}). Do not edit by hand.", sdk.version).unwrap();
    writeln!(code, "#![allow(clippy::all, clippy::pedantic, unused_mut, unused_unsafe, unused_imports, non_snake_case)]\n").unwrap();
    writeln!(code, "use {sys_path}::*;").unwrap();
    writeln!(code, "use crate::{{Context, Error, Event, Result, Wrapper}};").unwrap();
    writeln!(code, "use core::ffi::{{c_char, c_void}};").unwrap();
    writeln!(code, "#[allow(unused_imports)]\nuse crate::api_support::*;\n").unwrap();

    let mut docs = Vec::new();
    let mut index = Vec::new();

    for (class, methods) in &sdk.classes {
        let ver = &versions[class];
        let w = wrapper_name(class);
        let mut md = String::new();
        writeln!(md, "# {w} (`{ver}`)\n").unwrap();
        writeln!(
            md,
            "Rust: `rsvr_openvr::{}{w}`, from `{}`. Raw table: `sys::{}{class}_FnTable`.\n",
            module.map(|m| format!("legacy::{m}::")).unwrap_or_default(),
            match module {
                None => format!("ctx.{}()", accessor_name(class)),
                Some(m) => format!("ctx.get::<rsvr_openvr::legacy::{m}::{w}>()"),
            },
            module.map(|m| format!("legacy::{m}::")).unwrap_or_default()
        )
        .unwrap();

        writeln!(code, "/// Safe wrapper for `{ver}`. Every method of the interface, generated.").unwrap();
        writeln!(code, "///\n/// Raw access: [`{w}::raw`]. Reference: `docs/api/{}{class}.md`.", module.map(|m| format!("{m}/")).unwrap_or_default()).unwrap();
        writeln!(code, "#[derive(Copy, Clone)]\npub struct {w}<'c> {{\n    t: &'c {class}_FnTable,\n}}\n").unwrap();
        writeln!(code, "impl<'c> Wrapper<'c> for {w}<'c> {{\n    type Iface = {class};\n    fn from_table(t: &'c {class}_FnTable, _ctx: &'c Context) -> Self {{\n        Self {{ t }}\n    }}\n}}\n").unwrap();
        writeln!(code, "impl<'c> {w}<'c> {{").unwrap();
        writeln!(code, "    /// The raw C function table.\n    pub fn raw(&self) -> &'c {class}_FnTable {{\n        self.t\n    }}\n").unwrap();

        let mut n_unsafe = 0;
        for m in methods {
            let (sig, body, is_unsafe, notes) = method(class, ver, m, &consts, &error_enums, &struct_names, &typedef_enum, module);
            if is_unsafe {
                n_unsafe += 1;
            }
            let cpp = format!("{} {}({})", m.ret, m.name, m.params.iter().map(|p| format!("{} {}", p.ctype, p.name)).collect::<Vec<_>>().join(", "));
            let doc = sdk.docs.get(&(class.clone(), m.name.clone()));
            // Rust code
            writeln!(code, "    /// `{class}::{}`", m.name).unwrap();
            if let Some(d) = doc {
                writeln!(code, "    ///").unwrap();
                doc_block(&mut code, "    ", d);
            }
            writeln!(code, "    ///\n    /// C++: `{}`", cpp.replace('`', "'")).unwrap();
            for n in &notes {
                writeln!(code, "    ///\n    /// {n}").unwrap();
            }
            if is_unsafe {
                writeln!(code, "    ///\n    /// # Safety\n    /// Raw pointer arguments must be valid as Valve's documentation describes.").unwrap();
            }
            writeln!(code, "    #[doc(alias = \"{}\")]", m.name).unwrap();
            writeln!(code, "    {sig} {{\n{body}    }}\n").unwrap();
            // Markdown
            writeln!(md, "## `{}`\n", m.name).unwrap();
            writeln!(md, "```rust\n{}\n```\n", sig.trim_start_matches("pub ")).unwrap();
            writeln!(md, "C++: `{cpp}`\n").unwrap();
            for n in &notes {
                writeln!(md, "{n}\n").unwrap();
            }
            if let Some(d) = doc {
                writeln!(md, "Valve:\n\n```text\n{d}\n```\n").unwrap();
            }
        }
        writeln!(code, "}}\n").unwrap();
        if module.is_none() {
            writeln!(
                code,
                "impl Context {{\n    /// `{ver}`: see [`{w}`].\n    pub fn {}(&self) -> Result<{w}<'_>> {{\n        self.get::<{w}>()\n    }}\n}}\n",
                accessor_name(class)
            )
            .unwrap();
        }
        index.push((class.clone(), w.clone(), methods.len(), n_unsafe));
        docs.push((class.clone(), md));
    }
    Generated { code, docs, index }
}

#[allow(clippy::too_many_arguments)]
fn method(
    class: &str,
    label: &str,
    m: &Method,
    consts: &HashMap<String, String>,
    error_enums: &HashSet<String>,
    structs: &HashSet<String>,
    typedef_enum: &HashMap<String, String>,
    module: Option<&str>,
) -> (String, String, bool, Vec<String>) {
    let cnames: Vec<&str> = m.params.iter().map(|p| p.name.as_str()).collect();
    // Valve leaves `const` off many input arrays; methods that only send data
    // take shared slices.
    let input_only = ["Set", "Write", "Update", "Show", "Trigger", "Import", "Submit"].iter().any(|v| m.name.starts_with(v));
    let mut ps: Vec<P> = Vec::new();
    let mut filled: HashSet<String> = HashSet::new();
    // Pass 1: annotations and overrides decide which params feed others.
    for (idx, p) in m.params.iter().enumerate() {
        let ann = p.note.as_ref().and_then(|n| n.split_once(": ")).map(|(k, v)| (k.to_string(), v.to_string()));
        if let Some((k, v)) = &ann {
            match k.as_str() {
                "out_string" => {
                    if let Some(next) = cnames.get(idx + 1) {
                        filled.insert(next.to_string());
                    }
                }
                "array_count" | "out_array_count" => {
                    filled.insert(v.clone());
                }
                _ => {}
            }
        }
        for (c, mm, ptr, count, size) in SLICE_OVERRIDES {
            if *c == class && *mm == m.name && *ptr == p.name {
                filled.insert(count.to_string());
                if let Some(s) = size {
                    filled.insert(s.to_string());
                }
            }
        }
    }
    // Pass 2: classify.
    let mut prev_struct_ptr: Option<String> = None;
    for p in &m.params {
        let ann = p.note.as_ref().and_then(|n| n.split_once(": ")).map(|(k, v)| (k.to_string(), v.to_string()));
        let ct = parse(&p.ctype, typedef_enum);
        let rt = rust_type(&p.ctype, consts);
        let override_slice = SLICE_OVERRIDES.iter().find(|(c, mm, ptr, _, _)| *c == class && *mm == m.name && *ptr == p.name);
        // Counts and sizes fed by a slice or buffer; override slices'
        // element-size parameters become SizeOf further down.
        let kind = if filled.contains(&p.name) {
            Kind::Filled
        } else if let Some((_, _, _, count, _)) = override_slice {
            Kind::Slice { elem: ct.base.clone(), mutable: !ct.pointee_const && !input_only, count: count.to_string() }
        } else if let Some((k, v)) = &ann {
            match k.as_str() {
                "out_string" => Kind::OutString,
                "array_count" if !ct.raw_base && ct.ptr == 1 => Kind::Slice { elem: ct.base.clone(), mutable: !ct.pointee_const && !input_only, count: v.clone() },
                "out_array_count" if !ct.raw_base && ct.ptr == 1 => Kind::OutVec { elem: ct.base.clone(), count: v.clone() },
                _ => Kind::Raw(rt.clone()),
            }
        } else if ct.ptr == 0 {
            let is_size = (p.name.contains("Size") || p.name.starts_with("uncb")) && !p.name.contains("Buffer");
            match (&prev_struct_ptr, is_size) {
                (Some(s), true) => Kind::SizeOf(s.clone()),
                _ => Kind::Value(rt.clone()),
            }
        } else if ct.ptr == 1 && !ct.raw_base && ct.base == "c_char" && ct.pointee_const {
            Kind::Str { nullable: NULLABLE.iter().any(|(c, mm, pp)| *c == class && *mm == m.name && *pp == p.name) }
        } else if ct.ptr == 1 && !ct.raw_base && ct.base != "c_char" && error_enums.contains(&ct.base) && !ct.pointee_const {
            Kind::ErrOut(ct.base.clone())
        } else if ct.ptr == 1 && !ct.raw_base && ct.base != "c_char" && ct.pointee_const {
            Kind::Ref(ct.base.clone())
        } else if ct.ptr == 1 && !ct.raw_base && ct.base != "c_char" {
            Kind::Out(ct.base.clone())
        } else {
            Kind::Raw(rt.clone())
        };
        prev_struct_ptr = match &kind {
            Kind::Out(t) | Kind::Ref(t) if structs.contains(t) => Some(t.clone()),
            Kind::Slice { elem, .. } if structs.contains(elem) => Some(elem.clone()),
            _ => None,
        };
        let mut name = ident(&param_name(&p.name));
        if name == "r#self" || name == "self" {
            name = "this".into();
        }
        while ps.iter().any(|q| q.name == name) {
            name.push('_');
        }
        ps.push(P { c_name: p.name.clone(), name, kind });
    }
    // Override slices' size params become SizeOf.
    for (c, mm, ptr, _, size) in SLICE_OVERRIDES {
        if *c == class && *mm == m.name
            && let Some(size) = size
        {
            let elem = ps.iter().find(|q| q.c_name == *ptr).and_then(|q| if let Kind::Slice { elem, .. } = &q.kind { Some(elem.clone()) } else { None });
            if let (Some(elem), Some(q)) = (elem, ps.iter_mut().find(|q| q.c_name == *size)) {
                q.kind = Kind::SizeOf(elem);
            }
        }
    }

    let ret_ct = parse(&m.ret, typedef_enum);
    let ret_rt = rust_type(&m.ret, consts);
    let ret_is_err = ret_ct.ptr == 0 && error_enums.contains(&ret_ct.base);
    let ret_is_cstr = ret_ct.ptr == 1 && ret_ct.base == "c_char";
    let ret_raw = ret_ct.ptr > 0 && !ret_is_cstr;
    let has_outstring = ps.iter().any(|q| matches!(q.kind, Kind::OutString));
    let has_outvec = ps.iter().any(|q| matches!(q.kind, Kind::OutVec { .. }));
    let has_outs = ps.iter().any(|q| matches!(q.kind, Kind::Out(_) | Kind::OutString | Kind::OutVec { .. }));
    let ret_void = m.ret == "void";
    let ret_bool_flag = m.ret == "bool" && has_outs;
    let ret_is_size = has_outstring && m.ret.contains("uint32_t");
    let errout = ps.iter().find_map(|q| if let Kind::ErrOut(e) = &q.kind { Some(e.clone()) } else { None });
    let is_unsafe = ret_raw || ps.iter().any(|q| matches!(q.kind, Kind::Raw(_)));

    // Latest-SDK events come back as `Event` (typed payload accessors).
    let is_event = |t: &str| t == "VREvent_t" && module.is_none();
    let wrap_ty = |t: &str| if is_event(t) { "Event".to_string() } else { t.to_string() };
    let wrap_val = |t: &str, v: &str| if is_event(t) { format!("Event {{ raw: {v} }}") } else { v.to_string() };

    // Outputs: (type, expression)
    let mut outs: Vec<(String, String)> = Vec::new();
    let keep_ret = !(ret_void || ret_is_err || ret_bool_flag || ret_is_size);
    if keep_ret {
        if ret_is_cstr {
            outs.push(("String".into(), "unsafe { string_from_ptr(r) }".into()));
        } else {
            outs.push((ret_rt.clone(), "r".into()));
        }
    }
    for q in &ps {
        match &q.kind {
            Kind::Out(t) => outs.push((wrap_ty(t), wrap_val(t, &q.name))),
            Kind::OutString => outs.push(("String".into(), format!("string_from_buf(&{}_buf)", q.name))),
            Kind::OutVec { elem, .. } => outs.push((format!("Vec<{elem}>"), q.name.clone())),
            _ => {}
        }
    }
    let out_ty = match outs.len() {
        0 => "()".to_string(),
        1 => outs[0].0.clone(),
        _ => format!("({})", outs.iter().map(|o| o.0.clone()).collect::<Vec<_>>().join(", ")),
    };
    let out_expr = match outs.len() {
        0 => "()".to_string(),
        1 => outs[0].1.clone(),
        _ => format!("({})", outs.iter().map(|o| o.1.clone()).collect::<Vec<_>>().join(", ")),
    };
    let result_ty = if ret_bool_flag { format!("Option<{out_ty}>") } else { out_ty.clone() };

    // Signature
    let mut args = vec!["&self".to_string()];
    for q in &ps {
        match &q.kind {
            Kind::Value(t) => args.push(format!("{}: {t}", q.name)),
            Kind::Str { nullable: false } => args.push(format!("{}: &str", q.name)),
            Kind::Str { nullable: true } => args.push(format!("{}: Option<&str>", q.name)),
            Kind::Ref(t) => args.push(format!("{}: &{t}", q.name)),
            Kind::Slice { elem, mutable, .. } => args.push(format!("{}: &{}[{elem}]", q.name, if *mutable { "mut " } else { "" })),
            Kind::Raw(t) => args.push(format!("{}: {t}", q.name)),
            _ => {}
        }
    }
    let fname = snake(&m.name);
    let sig = format!("pub {}fn {fname}({}) -> Result<{result_ty}>", if is_unsafe { "unsafe " } else { "" }, args.join(", "));

    // Body
    let iface = label;
    let mut b = String::new();
    writeln!(b, "        let f = self.t.{}.ok_or(Error::Unsupported {{ interface: \"{iface}\", method: \"{}\" }})?;", m.name, m.name).unwrap();
    for q in &ps {
        match &q.kind {
            Kind::Str { nullable: false } => writeln!(b, "        let {0}_c = cstring({0})?;", q.name).unwrap(),
            Kind::Str { nullable: true } => writeln!(b, "        let {0}_c = {0}.map(cstring).transpose()?;", q.name).unwrap(),
            Kind::Out(t) => writeln!(b, "        let mut {}: {t} = Default::default();", q.name).unwrap(),
            Kind::ErrOut(e) => writeln!(b, "        let mut {}: {e} = Default::default();", q.name).unwrap(),
            Kind::OutString => writeln!(b, "        let mut {}_buf: Vec<u8> = vec![0; {}];", q.name, if ret_is_size { 256 } else { 32768 }).unwrap(),
            _ => {}
        }
    }
    // Two-call count query for Vec outputs.
    if has_outvec {
        for q in &ps {
            if let Kind::OutVec { elem, count } = &q.kind {
                let cn = ps.iter().find(|x| &x.c_name == count).map(|x| x.name.clone()).unwrap();
                writeln!(b, "        let mut {cn}: u32 = 0;").unwrap();
                let call_args = call_args(&ps, true);
                writeln!(b, "        unsafe {{ f({call_args}) }};").unwrap();
                writeln!(b, "        let mut {}: Vec<{elem}> = vec![Default::default(); {cn} as usize];", q.name).unwrap();
            }
        }
    }
    let call = format!("f({})", call_args(&ps, false));
    if has_outstring && ret_is_size {
        writeln!(b, "        let mut r;\n        loop {{\n            r = unsafe {{ {call} }};").unwrap();
        for q in &ps {
            if matches!(q.kind, Kind::OutString) {
                writeln!(b, "            if r as usize > {0}_buf.len() {{\n                {0}_buf.resize(r as usize, 0);\n                continue;\n            }}", q.name).unwrap();
            }
        }
        writeln!(b, "            break;\n        }}\n        let _ = r;").unwrap();
    } else if ret_void {
        writeln!(b, "        unsafe {{ {call} }};").unwrap();
    } else {
        writeln!(b, "        let r = unsafe {{ {call} }};").unwrap();
    }
    for q in &ps {
        if let Kind::OutVec { .. } = &q.kind {
            let cn = match &q.kind {
                Kind::OutVec { count, .. } => ps.iter().find(|x| &x.c_name == count).map(|x| x.name.clone()).unwrap(),
                _ => unreachable!(),
            };
            writeln!(b, "        {}.truncate({cn} as usize);", q.name).unwrap();
        }
    }
    let to_err = |e: &str, v: &str| -> String {
        let variant = error_variant(e);
        match module {
            None => format!("Error::{variant}({v})"),
            Some(_) => format!("Error::{variant}(crate::sys::{e}({v}.0))"),
        }
    };
    if ret_is_err {
        writeln!(b, "        if r != {}::default() {{\n            return Err({});\n        }}", ret_ct.base, to_err(&ret_ct.base, "r")).unwrap();
    }
    if let Some(e) = &errout {
        let q = ps.iter().find(|q| matches!(&q.kind, Kind::ErrOut(_))).unwrap();
        writeln!(b, "        if {0} != {e}::default() {{\n            return Err({1});\n        }}", q.name, to_err(e, &q.name)).unwrap();
    }
    if ret_bool_flag {
        writeln!(b, "        Ok(r.then(|| {out_expr}))").unwrap();
    } else {
        writeln!(b, "        Ok({out_expr})").unwrap();
    }

    let mut notes = Vec::new();
    if ret_bool_flag {
        notes.push("Returns `None` when the call returns `false`.".to_string());
    }
    if ret_is_size {
        notes.push("String output: retried with the size OpenVR asks for.".to_string());
    }
    if has_outvec {
        notes.push("Array output: queried for its count first, then filled.".to_string());
    }
    for q in &ps {
        if let Kind::Str { nullable: true } = q.kind {
            notes.push(format!("`{}`: `None` passes NULL.", q.name));
        }
    }
    (sig, b, is_unsafe, notes)
}

fn call_args(ps: &[P], count_query: bool) -> String {
    let mut v = Vec::new();
    for q in ps {
        let a = match &q.kind {
            Kind::Value(_) => q.name.clone(),
            Kind::Str { nullable: false } => format!("{}_c.as_ptr()", q.name),
            Kind::Str { nullable: true } => format!("{}_c.as_ref().map_or(core::ptr::null(), |s| s.as_ptr())", q.name),
            Kind::Ref(_) => q.name.clone(),
            Kind::Out(_) => format!("&mut {}", q.name),
            Kind::ErrOut(_) => format!("&mut {}", q.name),
            Kind::OutString => format!("{}_buf.as_mut_ptr().cast()", q.name),
            // Empty slices go over as null: OpenVR reads (null, 0) as
            // "none" (e.g. clearing an intersection mask).
            Kind::Slice { mutable: true, .. } => format!("slice_mut_ptr({}) as _", q.name),
            Kind::Slice { mutable: false, .. } => format!("slice_ptr({}) as _", q.name),
            Kind::OutVec { .. } => {
                if count_query {
                    "core::ptr::null_mut()".into()
                } else {
                    format!("{}.as_mut_ptr()", q.name)
                }
            }
            Kind::SizeOf(t) => format!("core::mem::size_of::<{t}>() as _"),
            Kind::Raw(_) => q.name.clone(),
            Kind::Filled => filled_expr(ps, &q.c_name),
        };
        v.push(a);
    }
    v.join(", ")
}

/// Expression for a parameter fed by another: a slice's count, an
/// out-string's buffer size, an out-vec's count pointer.
fn filled_expr(ps: &[P], c_name: &str) -> String {
    for (i, q) in ps.iter().enumerate() {
        match &q.kind {
            Kind::Slice { count, .. } if count == c_name => return format!("{}.len() as _", q.name),
            Kind::OutVec { count, .. } if count == c_name => {
                let cn = &ps.iter().find(|x| x.c_name == c_name).unwrap().name;
                return format!("&mut {cn}");
            }
            Kind::OutString if ps.get(i + 1).is_some_and(|n| n.c_name == c_name) => return format!("{}_buf.len() as _", q.name),
            _ => {}
        }
    }
    panic!("no source for filled parameter {c_name}")
}
