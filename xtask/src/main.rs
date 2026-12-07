//! Code generator for `rsvr-openvr-sys`.
//!
//! `cargo xtask gen`    — regenerate `crates/rsvr-openvr-sys/src/generated.rs`
//!                        from Valve's SDK files in `sdk/`.
//! `cargo xtask layout` — compile a C++ probe against `sdk/openvr.h` with
//!                        MSVC and write the expected struct layouts to
//!                        `crates/rsvr-openvr-sys/tests/layout_windows_x64.rs`.
//!
//! Inputs (all from one OpenVR SDK tag, see `sdk/VERSION`):
//! - `openvr_api.json`: every typedef, enum, const, struct and method.
//! - `openvr.h`: what the JSON leaves out — inherited struct fields, the two
//!   unions, which structs are 4-byte packed on Linux/macOS, and Valve's doc
//!   comments on each method.
//! - `openvr_capi.h`: the C function tables; method order is checked against
//!   it, because a table in the wrong order would call the wrong function.

use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

mod safe;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn main() {
    let cmd = std::env::args().nth(1).unwrap_or_default();
    match cmd.as_str() {
        "gen" => generate(),
        "layout" => layout(),
        _ => {
            eprintln!("usage: cargo xtask <gen|layout>");
            std::process::exit(2);
        }
    }
}

// ---------------------------------------------------------------- model

struct Field {
    name: String,
    ctype: String,
}

struct Struct {
    name: String,
    fields: Vec<Field>,
}

struct Param {
    name: String,
    ctype: String,
    note: Option<String>,
}

struct Method {
    name: String,
    ret: String,
    params: Vec<Param>,
}

struct Sdk {
    version: String,
    typedefs: Vec<(String, String)>,
    enums: Vec<(String, Vec<(String, i64)>)>,
    consts: Vec<(String, String, String)>,
    structs: Vec<Struct>,
    unions: Vec<Struct>,
    /// Interface name (no `vr::`) → methods in table order.
    classes: Vec<(String, Vec<Method>)>,
    /// Structs packed to 4 bytes on Linux/macOS (Valve keeps old mis-packing).
    packed4_unix: HashSet<String>,
    /// (class, method) → Valve's doc comment, plain text.
    docs: HashMap<(String, String), String>,
}

fn strip_vr(s: &str) -> String {
    s.trim().trim_start_matches("vr::").replace("vr::", "")
}

fn load(sdk: &Path) -> Sdk {
    let json: Value = serde_json::from_str(&std::fs::read_to_string(sdk.join("openvr_api.json")).unwrap()).unwrap();
    let header = std::fs::read_to_string(sdk.join("openvr.h")).unwrap().replace("\r\n", "\n");
    let capi = std::fs::read_to_string(sdk.join("openvr_capi.h")).unwrap().replace("\r\n", "\n");
    let version = std::fs::read_to_string(sdk.join("VERSION")).unwrap().trim().to_string();

    let mut typedefs = Vec::new();
    let mut seen = HashSet::new();
    for t in json["typedefs"].as_array().unwrap() {
        let name = strip_vr(t["typedef"].as_str().unwrap());
        if seen.insert(name.clone()) {
            typedefs.push((name, t["type"].as_str().unwrap().to_string()));
        }
    }

    let mut enums = Vec::new();
    for e in json["enums"].as_array().unwrap() {
        let name = strip_vr(e["enumname"].as_str().unwrap()).replace("::", "_");
        let values = e["values"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| (v["name"].as_str().unwrap().to_string(), v["value"].as_str().unwrap().parse::<i64>().unwrap()))
            .collect();
        enums.push((name, values));
    }

    let consts = json["consts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["constname"].as_str().unwrap().to_string(),
                c["consttype"].as_str().unwrap().to_string(),
                c["constval"].as_str().unwrap().to_string(),
            )
        })
        .collect();

    // `struct Derived : public Base` — the JSON lists only Derived's own fields.
    let inherit_re = Regex::new(r"struct\s+(\w+)\s*:\s*(?:public\s+)?(\w+)").unwrap();
    let bases: HashMap<String, String> =
        inherit_re.captures_iter(&header).map(|c| (c[1].to_string(), c[2].to_string())).collect();
    let mut own: BTreeMap<String, Vec<Field>> = BTreeMap::new();
    let mut order = Vec::new();
    for s in json["structs"].as_array().unwrap() {
        let name = strip_vr(s["struct"].as_str().unwrap());
        if name.contains("(anonymous)") {
            continue; // the two unions; taken from the header instead
        }
        if !Regex::new(&format!(r"(\bstruct\s+{name}\b|\}}\s*{name}\s*;)")).unwrap().is_match(&capi)
            && !Regex::new(&format!("struct {name}")).unwrap().is_match(&header)
        {
            continue; // C++-only helper classes (COpenVRContext etc.), not part of the C ABI
        }
        let fields = s["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| Field { name: f["fieldname"].as_str().unwrap().to_string(), ctype: f["fieldtype"].as_str().unwrap().to_string() })
            .collect();
        order.push(name.clone());
        own.insert(name, fields);
    }
    // C++ lays a derived struct's own fields out after the *whole* base,
    // tail padding included, so the base is embedded as a `base` field
    // rather than flattened.
    let structs = order
        .iter()
        .map(|n| {
            let mut fields = Vec::new();
            if let Some(b) = bases.get(n) {
                fields.push(Field { name: "base".into(), ctype: b.clone() });
            }
            fields.extend(own[n].iter().map(|f| Field { name: f.name.clone(), ctype: f.ctype.clone() }));
            Struct { name: n.clone(), fields }
        })
        .collect();

    let union_re = Regex::new(r"(?s)typedef union\s*\{(.*?)\}\s*(\w+)\s*;").unwrap();
    let member_re = Regex::new(r"(?m)^\s*(\w+)\s+(\w+)\s*;").unwrap();
    let unions = union_re
        .captures_iter(&header)
        .map(|c| Struct {
            name: c[2].to_string(),
            fields: member_re.captures_iter(&c[1]).map(|m| Field { name: m[2].to_string(), ctype: m[1].to_string() }).collect(),
        })
        .collect();

    // Linux/macOS `#pragma pack( push, 4 )` regions.
    let mut packed4_unix = HashSet::new();
    let struct_re = Regex::new(r"^\s*struct\s+(\w+)\s*$").unwrap();
    let mut in4 = false;
    for line in header.lines() {
        let l = line.replace(' ', "");
        if l.starts_with("#pragmapack(push,4)") {
            in4 = true;
        } else if l.starts_with("#pragmapack(pop)") {
            in4 = false;
        } else if in4 && let Some(c) = struct_re.captures(line) {
            packed4_unix.insert(c[1].to_string());
        }
    }

    let mut classes: Vec<(String, Vec<Method>)> = Vec::new();
    for m in json["methods"].as_array().unwrap() {
        let class = strip_vr(m["classname"].as_str().unwrap());
        let params = m["params"]
            .as_array()
            .map(|ps| {
                ps.iter()
                    .map(|p| {
                        let note = ["out_string", "array_count", "out_array_count", "out_buffer_count"]
                            .iter()
                            .find_map(|k| p.get(*k).and_then(|v| v.as_str()).map(|v| format!("{k}: {v}")));
                        Param { name: p["paramname"].as_str().unwrap().to_string(), ctype: p["paramtype"].as_str().unwrap().to_string(), note }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let method = Method { name: m["methodname"].as_str().unwrap().to_string(), ret: m["returntype"].as_str().unwrap().to_string(), params };
        match classes.iter_mut().find(|(c, _)| *c == class) {
            Some((_, ms)) => ms.push(method),
            None => classes.push((class, vec![method])),
        }
    }

    // Table order must equal openvr_capi.h's `VR_<Class>_FnTable`.
    let table_re = Regex::new(r"(?s)struct VR_(\w+)_FnTable\s*\{(.*?)\};").unwrap();
    let entry_re = Regex::new(r"\*(\w+)\)\(([^;]*)\);").unwrap();
    let capi_tables: HashMap<String, Vec<(String, usize)>> = table_re
        .captures_iter(&capi)
        .map(|c| {
            let entries = entry_re
                .captures_iter(&c[2])
                .map(|e| {
                    let args = e[2].trim_end_matches(')').trim();
                    let n = if args.is_empty() || args == "void" { 0 } else { args.split(',').count() };
                    (e[1].to_string(), n)
                })
                .collect();
            (c[1].to_string(), entries)
        })
        .collect();
    for (class, methods) in &classes {
        let Some(table) = capi_tables.get(class) else { panic!("{class}: no FnTable in openvr_capi.h") };
        let ours: Vec<(String, usize)> = methods.iter().map(|m| (m.name.clone(), m.params.len())).collect();
        assert_eq!(&ours, table, "{class}: method order/arity differs from openvr_capi.h");
    }

    // Doc comments: the comment block right above each `virtual ... Name(`.
    let mut docs = HashMap::new();
    let class_re = Regex::new(r"(?s)\n[ \t]*class (IVR\w+)\s*\{(.*?)\n[ \t]*\};").unwrap();
    let virt_re = Regex::new(r"^\s*virtual\s+.*?\b(\w+)\s*\(").unwrap();
    for c in class_re.captures_iter(&header) {
        let class = c[1].to_string();
        let mut pending: Vec<String> = Vec::new();
        let mut in_block = false;
        for line in c[2].lines() {
            let t = line.trim();
            if in_block || t.starts_with("/**") || t.starts_with("/*") {
                in_block = !t.contains("*/");
                pending.push(t.to_string());
                continue;
            }
            if t.starts_with("//") {
                pending.push(t.to_string());
                continue;
            }
            if let Some(v) = virt_re.captures(t) {
                let text = clean_comment(&pending);
                if !text.is_empty() {
                    docs.insert((class.clone(), v[1].to_string()), text);
                }
                pending.clear();
                continue;
            }
            if t.is_empty() {
                // A blank line ends a section header comment, not a doc block.
                pending.clear();
            } else {
                pending.clear();
            }
        }
    }

    Sdk { version, typedefs, enums, consts, structs, unions, classes, packed4_unix, docs }
}

fn clean_comment(lines: &[String]) -> String {
    let mut out = Vec::new();
    for l in lines {
        let mut t = l.as_str();
        for p in ["/**", "/*", "//", "*/"] {
            t = t.trim_start_matches(p);
        }
        let t = t.trim_end_matches("*/").trim_start_matches('*').trim();
        if t.chars().all(|c| c == '-' || c == '=' || c == '*') {
            continue;
        }
        out.push(t.to_string());
    }
    while out.first().is_some_and(|s| s.is_empty()) {
        out.remove(0);
    }
    while out.last().is_some_and(|s| s.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

// ---------------------------------------------------------------- types

const OPAQUE: &[&str] = &["VkDevice_T", "VkInstance_T", "VkPhysicalDevice_T", "VkQueue_T", "ID3D12Resource", "ID3D12CommandQueue"];

fn base_type(b: &str) -> String {
    match b {
        "void" => "c_void".into(),
        "char" => "c_char".into(),
        "bool" | "_Bool" => "bool".into(),
        "uint8_t" => "u8".into(),
        "uint16_t" | "unsigned short" => "u16".into(),
        "uint32_t" => "u32".into(),
        "uint64_t" => "u64".into(),
        "int" | "int32_t" => "i32".into(),
        "float" => "f32".into(),
        "double" => "f64".into(),
        other => strip_vr(other).replace("::", "_"),
    }
}

/// C type string from the JSON → Rust type.
fn rust_type(ctype: &str, consts: &HashMap<String, String>) -> String {
    let t = ctype.trim();
    // Arrays: `float [3][4]` → [[f32; 4]; 3].
    if let Some(i) = t.find('[') {
        let elem = rust_type(&t[..i], consts);
        let dims: Vec<String> = Regex::new(r"\[(\w+)\]")
            .unwrap()
            .captures_iter(&t[i..])
            .map(|c| {
                let d = c[1].to_string();
                if d.chars().all(|ch| ch.is_ascii_digit()) { d } else { format!("{} as usize", consts.get(&d).cloned().unwrap_or(d)) }
            })
            .collect();
        return dims.iter().rev().fold(elem, |acc, d| format!("[{acc}; {d}]"));
    }
    let parts: Vec<&str> = t.split('*').collect();
    let levels = parts.len() - 1;
    let mut base = parts[0].trim().to_string();
    let base_const = base.starts_with("const ") || base.ends_with(" const");
    for kw in ["const ", "struct ", "enum ", "class ", "union "] {
        base = base.replace(kw, "");
    }
    let base = base.trim_end_matches(" const").trim().to_string();
    let is_class = parts[0].contains("class ");
    let mut ty = if is_class { "c_void".to_string() } else { base_type(&base) };
    for (lvl, part) in parts.iter().enumerate().take(levels) {
        // Pointee constness: base for the first level, else the qualifier
        // written after the previous `*`.
        let pointee_const = if lvl == 0 { base_const } else { part.contains("const") };
        ty = format!("*{} {ty}", if pointee_const { "const" } else { "mut" });
    }
    ty
}

const KEYWORDS: &[&str] = &[
    "type", "ref", "fn", "match", "in", "loop", "move", "use", "self", "mod", "struct", "enum", "trait", "impl", "where", "box", "crate",
    "override", "abstract", "become", "do", "final", "macro", "priv", "typeof", "unsized", "virtual", "yield", "async", "await", "dyn", "try", "gen",
    "as", "break", "const", "continue", "else", "extern", "false", "for", "if", "let", "mut", "pub", "return", "static", "super", "true", "unsafe", "while",
];

fn ident(n: &str) -> String {
    if KEYWORDS.contains(&n) { format!("r#{n}") } else { n.to_string() }
}

fn rust_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn doc_block(out: &mut String, indent: &str, text: &str) {
    // Fenced as `text` so rustdoc neither doctests indented lines nor
    // resolves Valve's brackets as intra-doc links.
    writeln!(out, "{indent}/// ```text").unwrap();
    for l in text.lines() {
        let l = l.replace("```", "'''");
        if l.is_empty() { writeln!(out, "{indent}///").unwrap() } else { writeln!(out, "{indent}/// {l}").unwrap() }
    }
    writeln!(out, "{indent}/// ```").unwrap();
}

// ---------------------------------------------------------------- gen

/// (SDK dir, module name: `None` for the crate root / latest SDK)
fn targets() -> Vec<(PathBuf, Option<String>)> {
    let mut t = vec![(root().join("sdk"), None)];
    let mut legacy: Vec<PathBuf> =
        std::fs::read_dir(root().join("sdk/legacy")).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    legacy.sort();
    for d in legacy {
        let tag = d.file_name().unwrap().to_string_lossy().to_string();
        t.push((d, Some(tag.replace('.', "_"))));
    }
    t
}

fn generate() {
    let mut mods = Vec::new();
    for (dir, module) in targets() {
        generate_one(&dir, module.as_deref());
        let sdk = load(&dir);
        generate_safe(&sdk, module.as_deref());
        if module.is_none() {
            generate_errors(&sdk);
        }
        mods.extend(module);
    }
    let mut m = String::new();
    m.push_str("// @generated by `cargo xtask gen`. Do not edit by hand.\n");
    m.push_str("//! Complete bindings of older SDKs, for interface versions the latest SDK\n");
    m.push_str("//! dropped. Use each module's types with its own interfaces: enum values\n");
    m.push_str("//! differ between versions (e.g. `VROverlayFlags` were indices, now bits).\n\n");
    for md in &mods {
        writeln!(m, "pub mod {md};").unwrap();
    }
    let mut api = String::from("// @generated by `cargo xtask gen`. Do not edit by hand.

pub mod errors;
pub mod latest;
");
    for md in &mods {
        writeln!(api, "pub mod {md};").unwrap();
    }
    api.push_str("
/// Safe wrappers for older SDKs' interface versions (types from
/// `sys::legacy::<sdk>`), reached with `ctx.get::<legacy::<sdk>::Name>()`.
pub mod legacy {
");
    for md in &mods {
        writeln!(api, "    pub use super::{md};").unwrap();
    }
    api.push_str("}
");
    std::fs::write(root().join("crates/rsvr-openvr/src/api/mod.rs"), api).unwrap();
    std::fs::create_dir_all(root().join("crates/rsvr-openvr-sys/src/legacy")).unwrap();
    std::fs::write(root().join("crates/rsvr-openvr-sys/src/legacy/mod.rs"), m).unwrap();
}

fn generate_one(dir: &Path, module: Option<&str>) {
    let sdk = load(dir);
    let mut const_types: HashMap<String, String> = HashMap::new();
    for (n, _, v) in &sdk.consts {
        const_types.insert(n.clone(), v.clone());
    }
    let enum_names: HashSet<String> = sdk.enums.iter().map(|(n, _)| n.clone()).collect();
    let union_names: HashSet<String> = sdk.unions.iter().map(|u| u.name.clone()).collect();

    let mut o = String::new();
    writeln!(o, "// @generated by `cargo xtask gen` from sdk/ (OpenVR SDK {}). Do not edit by hand.", sdk.version).unwrap();
    writeln!(o, "#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]\n").unwrap();
    writeln!(o, "use core::ffi::{{c_char, c_void, CStr}};").unwrap();
    writeln!(o, "use core::fmt;\n").unwrap();
    writeln!(o, "/// OpenVR SDK tag these bindings were generated from.").unwrap();
    writeln!(o, "pub const SDK_VERSION: &str = \"{}\";\n", sdk.version).unwrap();

    writeln!(o, "// ---- opaque graphics API types\n").unwrap();
    for n in OPAQUE {
        writeln!(o, "/// Opaque graphics-API object; only ever used behind a pointer.\n#[repr(C)]\npub struct {n} {{ _opaque: [u8; 0] }}").unwrap();
    }

    writeln!(o, "\n// ---- typedefs\n").unwrap();
    for (name, ty) in &sdk.typedefs {
        if union_names.contains(name) || ty.starts_with("union ") {
            continue;
        }
        writeln!(o, "pub type {name} = {};", rust_type(ty, &const_types)).unwrap();
    }

    writeln!(o, "\n// ---- enums\n//\n// Newtypes over i32, not Rust enums: the runtime can return values newer\n// than this SDK, and an unknown value in a Rust enum is undefined behaviour.\n").unwrap();
    for (name, values) in &sdk.enums {
        writeln!(o, "#[repr(transparent)]\n#[derive(Copy, Clone, PartialEq, Eq, Hash, Default)]\npub struct {name}(pub i32);\n").unwrap();
        writeln!(o, "impl {name} {{").unwrap();
        for (v, n) in values {
            writeln!(o, "    pub const {v}: Self = Self({n});").unwrap();
        }
        writeln!(o, "\n    /// The SDK's name for this value; `None` for values newer than the SDK.").unwrap();
        writeln!(o, "    pub const fn name(self) -> Option<&'static str> {{\n        match self.0 {{").unwrap();
        let mut seen_vals = HashSet::new();
        for (v, n) in values {
            if seen_vals.insert(*n) {
                writeln!(o, "            {n} => Some(\"{v}\"),").unwrap();
            }
        }
        writeln!(o, "            _ => None,\n        }}\n    }}\n}}\n").unwrap();
        writeln!(
            o,
            "impl fmt::Debug for {name} {{\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{\n        match self.name() {{\n            Some(n) => write!(f, \"{name}::{{n}}\"),\n            None => write!(f, \"{name}({{}})\", self.0),\n        }}\n    }}\n}}\n"
        )
        .unwrap();
    }

    writeln!(o, "// ---- constants\n").unwrap();
    for (name, ty, val) in &sdk.consts {
        if ty.contains("char") {
            writeln!(o, "pub const {name}: &CStr = c\"{}\";", rust_str(val)).unwrap();
        } else {
            let rt = rust_type(ty.trim_start_matches("const "), &const_types);
            writeln!(o, "pub const {name}: {rt} = {val};").unwrap();
        }
    }

    writeln!(o, "\n// ---- unions\n").unwrap();
    for u in &sdk.unions {
        writeln!(o, "#[repr(C)]\n#[derive(Copy, Clone)]\npub union {} {{", u.name).unwrap();
        for f in &u.fields {
            writeln!(o, "    pub {}: {},", ident(&f.name), rust_type(&f.ctype, &const_types)).unwrap();
        }
        writeln!(o, "}}\n").unwrap();
        writeln!(o, "impl Default for {} {{\n    fn default() -> Self {{\n        // SAFETY: plain-old-data; all-zero is a valid value.\n        unsafe {{ core::mem::zeroed() }}\n    }}\n}}\n", u.name).unwrap();
    }

    writeln!(o, "// ---- structs\n").unwrap();
    for s in &sdk.structs {
        let has_union = s.fields.iter().any(|f| union_names.contains(&base_type(&f.ctype.replace("struct ", ""))));
        if sdk.packed4_unix.contains(&s.name) {
            writeln!(o, "/// 4-byte packed on Linux/macOS, as in Valve's header.").unwrap();
            writeln!(o, "#[cfg_attr(any(target_os = \"linux\", target_os = \"macos\"), repr(C, packed(4)))]").unwrap();
            writeln!(o, "#[cfg_attr(not(any(target_os = \"linux\", target_os = \"macos\")), repr(C))]").unwrap();
        } else {
            writeln!(o, "#[repr(C)]").unwrap();
        }
        writeln!(o, "#[derive(Copy, Clone{})]", if has_union { "" } else { ", Debug" }).unwrap();
        writeln!(o, "pub struct {} {{", s.name).unwrap();
        for f in &s.fields {
            writeln!(o, "    pub {}: {},", ident(&f.name), rust_type(&f.ctype, &const_types)).unwrap();
        }
        writeln!(o, "}}\n").unwrap();
        writeln!(o, "impl Default for {} {{\n    fn default() -> Self {{\n        // SAFETY: plain-old-data; all-zero is a valid value.\n        unsafe {{ core::mem::zeroed() }}\n    }}\n}}\n", s.name).unwrap();
    }
    let _ = enum_names;

    writeln!(o, "// ---- interfaces\n//\n// Each interface is a table of C function pointers, fetched from the runtime\n// with `VR_GetGenericInterface(\"FnTable:<Version>\")`. Entries are `Option`\n// so a table can be partially filled (test backends); SteamVR fills them all.\n").unwrap();
    if module.is_some() {
        o.push_str("use crate::Interface;\n\n");
    } else {
    writeln!(o, "/// An OpenVR interface: its version string and function table type.\n///\n/// # Safety\n/// `FnTable` must be the exact C layout of the table named by `FN_TABLE`.\npub unsafe trait Interface {{\n    /// `IVRSystem_026` etc.\n    const VERSION: &'static CStr;\n    /// `FnTable:IVRSystem_026` etc.: the name to ask the runtime for.\n    const FN_TABLE: &'static CStr;\n    type FnTable: 'static;\n}}\n").unwrap();
    }
    let versions: HashMap<String, String> = sdk
        .consts
        .iter()
        .filter(|(n, _, _)| n.ends_with("_Version") && n.starts_with("IVR"))
        .map(|(n, _, v)| (n.trim_end_matches("_Version").to_string(), v.clone()))
        .collect();
    for (class, methods) in &sdk.classes {
        let Some(ver) = versions.get(class) else { panic!("{class}: no version constant") };
        writeln!(o, "/// Function table for `{ver}`.").unwrap();
        writeln!(o, "#[repr(C)]\n#[derive(Copy, Clone, Default)]\npub struct {class}_FnTable {{").unwrap();
        let mut seen_names = HashSet::new();
        for m in methods {
            assert!(seen_names.insert(m.name.clone()), "{class}::{} overloaded", m.name);
            let doc = sdk.docs.get(&(class.clone(), m.name.clone()));
            let sig = format!(
                "{} {}({})",
                m.ret,
                m.name,
                m.params.iter().map(|p| format!("{} {}", p.ctype, p.name)).collect::<Vec<_>>().join(", ")
            );
            writeln!(o, "    /// `{}`", sig.replace('`', "'")).unwrap();
            let notes: Vec<String> = m.params.iter().filter_map(|p| p.note.as_ref().map(|n| format!("`{}`: {n}", p.name))).collect();
            if !notes.is_empty() {
                writeln!(o, "    ///\n    /// Buffers: {}", notes.join("; ")).unwrap();
            }
            if let Some(d) = doc {
                writeln!(o, "    ///").unwrap();
                doc_block(&mut o, "    ", d);
            }
            let args: Vec<String> = m.params.iter().map(|p| format!("{}: {}", ident(&p.name), rust_type(&p.ctype, &const_types))).collect();
            let ret = if m.ret == "void" { String::new() } else { format!(" -> {}", rust_type(&m.ret, &const_types)) };
            writeln!(o, "    pub {}: Option<unsafe extern \"system\" fn({}){ret}>,", m.name, args.join(", ")).unwrap();
        }
        writeln!(o, "}}\n").unwrap();
        writeln!(o, "/// Marker for the `{ver}` interface; see [`Interface`].\npub enum {class} {{}}\n").unwrap();
        writeln!(o, "unsafe impl Interface for {class} {{\n    const VERSION: &'static CStr = c\"{ver}\";\n    const FN_TABLE: &'static CStr = c\"FnTable:{ver}\";\n    type FnTable = {class}_FnTable;\n}}\n").unwrap();
    }

    let out = match module {
        None => root().join("crates/rsvr-openvr-sys/src/generated.rs"),
        Some(m) => root().join(format!("crates/rsvr-openvr-sys/src/legacy/{m}.rs")),
    };
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(&out, o).unwrap();
    eprintln!(
        "wrote {} ({} enums, {} structs, {} unions, {} interfaces, {} methods, {} documented)",
        out.display(),
        sdk.enums.len(),
        sdk.structs.len(),
        sdk.unions.len(),
        sdk.classes.len(),
        sdk.classes.iter().map(|(_, m)| m.len()).sum::<usize>(),
        sdk.docs.len()
    );
}

// ---------------------------------------------------------------- safe layer + docs

/// Write the safe wrappers and Markdown reference for one SDK.
fn generate_safe(sdk: &Sdk, module: Option<&str>) {
    let g = safe::generate(sdk, module);
    let api_dir = root().join("crates/rsvr-openvr/src/api");
    std::fs::create_dir_all(&api_dir).unwrap();
    std::fs::write(api_dir.join(format!("{}.rs", module.unwrap_or("latest"))), &g.code).unwrap();

    let docs_dir = match module {
        None => root().join("docs/api"),
        Some(m) => root().join("docs/api/legacy").join(m),
    };
    let _ = std::fs::remove_dir_all(docs_dir.join("interfaces"));
    std::fs::create_dir_all(docs_dir.join("interfaces")).unwrap();
    for (class, md) in &g.docs {
        std::fs::write(docs_dir.join("interfaces").join(format!("{class}.md")), md).unwrap();
    }
    std::fs::write(docs_dir.join("enums.md"), enums_md(sdk)).unwrap();
    std::fs::write(docs_dir.join("structs.md"), structs_md(sdk)).unwrap();

    let mut idx = String::new();
    writeln!(idx, "# OpenVR SDK {} API reference\n", sdk.version).unwrap();
    writeln!(idx, "Generated by `cargo xtask gen`; search it with grep. Each interface file lists every method with its safe Rust signature, the C++ signature and Valve's documentation.\n").unwrap();
    writeln!(idx, "- [enums.md](enums.md): every enum value with its number\n- [structs.md](structs.md): every struct's fields\n").unwrap();
    writeln!(idx, "| Interface | Rust | Methods | Unsafe |\n|---|---|---|---|").unwrap();
    for (class, w, n, u) in &g.index {
        let rust = match module {
            None => format!("`ctx.{}()` → `{w}`", safe::accessor_name(class)),
            Some(m) => format!("`ctx.get::<legacy::{m}::{w}>()`"),
        };
        writeln!(idx, "| [{class}](interfaces/{class}.md) | {rust} | {n} | {u} |").unwrap();
    }
    std::fs::write(docs_dir.join("README.md"), idx).unwrap();
    let total: usize = g.index.iter().map(|i| i.2).sum();
    let unsafe_n: usize = g.index.iter().map(|i| i.3).sum();
    eprintln!("safe layer {}: {} interfaces, {total} methods ({unsafe_n} unsafe)", module.unwrap_or("latest"), g.index.len());
}

fn enums_md(sdk: &Sdk) -> String {
    let mut o = format!("# Enums (OpenVR SDK {})\n\nRust: `sys::Name::Value`, e.g. `sys::EVREye::Eye_Left`. Values are `i32` newtypes.\n\n", sdk.version);
    for (name, values) in &sdk.enums {
        writeln!(o, "## {name}\n\n| Value | Number |\n|---|---|").unwrap();
        for (v, n) in values {
            writeln!(o, "| `{v}` | {n} |").unwrap();
        }
        o.push('\n');
    }
    o
}

fn structs_md(sdk: &Sdk) -> String {
    let consts: HashMap<String, String> = sdk.consts.iter().map(|(n, _, v)| (n.clone(), v.clone())).collect();
    let mut o = format!("# Structs and unions (OpenVR SDK {})\n\nRust: `sys::Name`, `#[repr(C)]`, `Default` = all zero. `base` = the C++ base struct.\n\n", sdk.version);
    for s in sdk.structs.iter().chain(sdk.unions.iter()) {
        writeln!(o, "## {}\n\n| Field | Rust type | C type |\n|---|---|---|", s.name).unwrap();
        for f in &s.fields {
            writeln!(o, "| `{}` | `{}` | `{}` |", f.name, rust_type(&f.ctype, &consts), f.ctype).unwrap();
        }
        o.push('\n');
    }
    o
}

/// The crate's `Error` enum: fixed variants plus one per OpenVR error enum.
fn generate_errors(sdk: &Sdk) {
    let errs: Vec<&String> = sdk.enums.iter().map(|(n, _)| n).filter(|n| n.ends_with("Error")).collect();
    let mut o = String::new();
    writeln!(o, "// @generated by `cargo xtask gen`. Do not edit by hand.\n\nuse crate::sys;\n").unwrap();
    writeln!(o, "/// Everything that can go wrong talking to OpenVR.\n///\n/// One variant per OpenVR error enum, holding it unchanged; its `Debug`\n/// prints the SDK name (`EVROverlayError::VROverlayError_UnknownOverlay`).\n#[derive(Debug)]\n#[non_exhaustive]\npub enum Error {{").unwrap();
    writeln!(o, "    /// `openvr_api` could not be loaded (SteamVR not installed?).\n    Load(sys::LoadError),\n    /// Another `Context` is alive. OpenVR is process-global.\n    AlreadyInitialized,\n    /// The runtime doesn't offer this interface version (SteamVR too old,\n    /// or a test backend without it).\n    InterfaceUnavailable {{ interface: &'static str, error: sys::EVRInitError }},\n    /// The runtime's function table lacks this method (test backends only;\n    /// SteamVR fills every entry).\n    Unsupported {{ interface: &'static str, method: &'static str }},\n    /// A string argument contained a NUL byte.\n    Nul(std::ffi::NulError),").unwrap();
    for e in &errs {
        writeln!(o, "    /// `{e}` from an OpenVR call (`Init` = `VR_Init` failed; see [`Error::hint`]).\n    {}(sys::{e}),", safe::error_variant(e)).unwrap();
    }
    writeln!(o, "}}\n").unwrap();
    writeln!(o, "impl core::fmt::Display for Error {{\n    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {{\n        match self {{").unwrap();
    writeln!(o, "            Error::Load(e) => write!(f, \"{{e}}\"),\n            Error::AlreadyInitialized => write!(f, \"OpenVR is already initialized in this process\"),\n            Error::InterfaceUnavailable {{ interface, error }} => write!(f, \"{{interface}} unavailable: {{error:?}}\"),\n            Error::Unsupported {{ interface, method }} => write!(f, \"{{interface}}::{{method}} is not implemented by this runtime\"),\n            Error::Nul(e) => write!(f, \"string argument contains NUL: {{e}}\"),").unwrap();
    for e in &errs {
        writeln!(o, "            Error::{}(e) => {{\n                write!(f, \"{{e:?}}\")?;\n                if let Some(h) = self.hint() {{\n                    write!(f, \" ({{h}})\")?;\n                }}\n                Ok(())\n            }}", safe::error_variant(e)).unwrap();
    }
    writeln!(o, "        }}\n    }}\n}}\n").unwrap();
    for e in &errs {
        writeln!(o, "impl From<sys::{e}> for Error {{\n    fn from(e: sys::{e}) -> Self {{\n        Error::{}(e)\n    }}\n}}\n", safe::error_variant(e)).unwrap();
    }
    std::fs::write(root().join("crates/rsvr-openvr/src/api/errors.rs"), o).unwrap();
}

// ---------------------------------------------------------------- layout

fn layout() {
    for (sdk_dir, module) in targets() {
        layout_one(&sdk_dir, module.as_deref());
    }
}

fn layout_one(sdk_dir: &Path, module: Option<&str>) {
    let sdk = load(sdk_dir);
    let dir = root().join("target/layout-probe").join(module.unwrap_or("latest"));
    std::fs::create_dir_all(&dir).unwrap();
    let header = std::fs::read_to_string(sdk_dir.join("openvr.h")).unwrap();

    // The runtime is C++ and reads the C++ structs, so openvr.h is the truth
    // (openvr_capi.h even drops inherited fields from
    // VRVulkanTextureArrayData_t). Driver-side types that openvr.h doesn't
    // declare (PathRead_t etc.) are checked against openvr_capi.h.
    let mut probes = [(String::new(), "probe_cpp", "#include \"openvr.h\"\nusing namespace vr;"), (String::new(), "probe_capi", "#include \"openvr_capi.h\"")];
    for (src, _, include) in probes.iter_mut() {
        writeln!(src, "#include <cstdio>\n#include <cstddef>\n{include}\nint main() {{").unwrap();
    }
    let mut names = BTreeSet::new();
    for s in sdk.structs.iter().chain(sdk.unions.iter()) {
        if !names.insert(s.name.clone()) {
            continue;
        }
        let in_cpp = Regex::new(&format!(r"(\bstruct\s+{0}\b|\}}\s*{0}\s*;)", s.name)).unwrap().is_match(&header);
        let src = &mut probes[if in_cpp { 0 } else { 1 }].0;
        let name = &s.name;
        writeln!(src, "  printf(\"    assert_eq!((size_of::<{name}>(), align_of::<{name}>()), (%zu, %zu), \\\"{name}\\\");\\n\", sizeof({name}), alignof({name}));").unwrap();
        for f in &s.fields {
            if f.name == "base" {
                writeln!(src, "  printf(\"    assert_eq!(offset_of!({name}, base), 0, \\\"{name}.base\\\");\\n\");").unwrap();
                continue;
            }
            writeln!(
                src,
                "  printf(\"    assert_eq!(offset_of!({name}, {}), %zu, \\\"{name}.{}\\\");\\n\", offsetof({name}, {}));",
                ident(&f.name),
                f.name,
                f.name
            )
            .unwrap();
        }
    }

    let vswhere = r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe";
    let vs = std::process::Command::new(vswhere).args(["-latest", "-products", "*", "-property", "installationPath"]).output().expect("vswhere");
    let vs = String::from_utf8(vs.stdout).unwrap().trim().to_string();
    let vcvars = format!(r"{vs}\VC\Auxiliary\Build\vcvars64.bat");
    let mut asserts = String::new();
    for (src, stem, _) in probes.iter_mut() {
        writeln!(src, "  return 0;\n}}").unwrap();
        std::fs::write(dir.join(format!("{stem}.cpp")), &*src).unwrap();
        let script = format!(
            "@echo off\r\ncall \"{vcvars}\" >nul\r\ncd /d \"{}\"\r\ncl /nologo /std:c++17 /EHsc /wd4996 /I \"{}\" {stem}.cpp >{stem}.log 2>&1 || (type {stem}.log & exit /b 1)\r\n",
            dir.display(),
            sdk_dir.display()
        );
        std::fs::write(dir.join(format!("{stem}.bat")), script).unwrap();
        let st = std::process::Command::new("cmd").arg("/c").arg(dir.join(format!("{stem}.bat"))).status().unwrap();
        assert!(st.success(), "{stem} build failed, see target/layout-probe/{stem}.log");
        let run = std::process::Command::new(dir.join(format!("{stem}.exe"))).output().expect("run probe");
        assert!(run.status.success(), "{stem}.exe failed");
        asserts.push_str(&String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"));
    }

    let mut t = String::new();
    writeln!(t, "// @generated by `cargo xtask layout`: sizes and offsets MSVC x64 reports for\n// sdk/openvr.h, and sdk/openvr_capi.h for driver-side types (OpenVR SDK {}).\n// Do not edit by hand.\n", sdk.version).unwrap();
    writeln!(t, "#![cfg(all(windows, target_pointer_width = \"64\"))]\n#![allow(non_snake_case)]\n\nuse core::mem::{{align_of, offset_of, size_of}};\nuse rsvr_openvr_sys::{}*;\n\n#[test]\nfn struct_layouts_match_msvc() {{", module.map(|m| format!("legacy::{m}::")).unwrap_or_default()).unwrap();
    t.push_str(&asserts);
    writeln!(t, "}}").unwrap();
    let out = match module {
        None => root().join("crates/rsvr-openvr-sys/tests/layout_windows_x64.rs"),
        Some(m) => root().join(format!("crates/rsvr-openvr-sys/tests/layout_{m}_windows_x64.rs")),
    };
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(&out, t).unwrap();
    eprintln!("wrote {} ({} types)", out.display(), names.len());
}
