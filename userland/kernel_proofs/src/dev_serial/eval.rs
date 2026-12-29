// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The value of a caps expression of the kernel source, as a build computes
//! it: `Capability::X.bit()` from the enum, `serial_debug_cap()` and
//! `tool_start_caps()` by the build, a hex literal, or a `u64` const of the
//! tree, read and evaluated in turn. Any other term fails the test rather
//! than being guessed.

use super::read::{bare, split_top};

const SRC: &str = "../../src";

/// The bit of `Capability::name`, read from the enum of the kernel.
fn bit(name: &str) -> u64 {
    let defs =
        bare(&std::fs::read_to_string(format!("{SRC}/capabilities/types/defs.rs")).expect("defs"));
    let at = defs.find(&format!("{name}=1<<")).unwrap_or_else(|| panic!("no Capability::{name}"));
    let shift: String =
        defs[at + name.len() + 4..].chars().take_while(char::is_ascii_digit).collect();
    1 << shift.parse::<u32>().expect("shift")
}

/// The expression of `const name: u64` in the module `path` names.
fn constant(path: &str, name: &str) -> String {
    let dir = match path.strip_prefix("super::") {
        Some(_) => format!("{SRC}/userspace/tool_capsules"),
        None => format!("{SRC}/{}", path.trim_start_matches("crate::").replace("::", "/")),
    };
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .map(|d| d.filter_map(|e| Some(e.ok()?.path().to_str()?.to_string())).collect())
        .unwrap_or_default();
    files.push(format!("{dir}.rs"));
    let key = format!("const{name}:u64=");
    for f in files.iter().filter(|f| f.ends_with(".rs")) {
        let code = bare(&std::fs::read_to_string(f).unwrap_or_default());
        if let Some(at) = code.find(&key) {
            let rest = &code[at + key.len()..];
            return rest[..rest.find(';').expect("const end")].to_string();
        }
    }
    panic!("no const {name} under {dir}")
}

/// The body `tool_start_caps` must have for the reader to evaluate it, and
/// the gate of its module.
const START_CAPS: &str = "pub(super)constfntool_start_caps()->u64{Capability::LocalSign.bit()|Capability::ProcessSpawn.bit()}";
const START_GATE: &str = "#[cfg(all(feature=\"nonos-dev-attest\",any(feature=\"nonos-capsule-cc-test\",feature=\"nonos-capsule-rustc-test\",feature=\"nonos-capsule-go-test\")))]modstart_caps;";

/// LocalSign and ProcessSpawn, once the source of `tool_start_caps` and of
/// its module gate is read to say so. A kernel without `dev` does not
/// compile the module, so an entry it builds that names it fails here.
fn start_caps(dev: bool) -> u64 {
    let read = |f: &str| {
        bare(&std::fs::read_to_string(format!("{SRC}/userspace/tool_capsules/{f}")).expect(f))
    };
    assert!(read("start_caps.rs").contains(START_CAPS), "tool_start_caps moved");
    assert!(read("mod.rs").contains(START_GATE), "start_caps is not held to nonos-dev-attest");
    assert!(dev, "tool_start_caps on a kernel without nonos-dev-attest");
    bit("LocalSign") | bit("ProcessSpawn")
}

/// The body `tool_box_cap` must have for the reader to evaluate it, and the
/// gate of its module.
const BOX_CAP: &str = "pub(super)constfntool_box_cap()->u64{Capability::ProcessSpawn.bit()}";
const BOX_GATE: &str =
    "#[cfg(all(feature=\"nonos-dev-attest\",feature=\"nonos-capsule-agent\"))]modbox_cap;";

/// ProcessSpawn, once the source of `tool_box_cap` and of its module gate is
/// read to say so.
fn box_cap(dev: bool) -> u64 {
    let read = |f: &str| {
        bare(&std::fs::read_to_string(format!("{SRC}/userspace/tool_capsules/{f}")).expect(f))
    };
    assert!(read("box_cap.rs").contains(BOX_CAP), "tool_box_cap moved");
    assert!(read("mod.rs").contains(BOX_GATE), "box_cap is not held to nonos-dev-attest");
    assert!(dev, "tool_box_cap on a kernel without nonos-dev-attest");
    bit("ProcessSpawn")
}

/// The value of the `|` union `expr` in a build with or without
/// capsule-serial-debug, and with or without nonos-dev-attest.
pub fn eval(expr: &str, serial: bool, dev: bool) -> u64 {
    split_top(expr).iter().fold(0, |acc, t| acc | term(t, serial, dev))
}

fn term(t: &str, serial: bool, dev: bool) -> u64 {
    if t == "crate::capabilities::serial_debug_cap()" {
        return if serial { bit("Debug") } else { 0 };
    }
    if t == "tool_start_caps()" {
        return start_caps(dev);
    }
    if t == "super::box_cap::tool_box_cap()" {
        return box_cap(dev);
    }
    if let Some(cap) = t.strip_suffix(".bit()").and_then(|c| c.rsplit("Capability::").next()) {
        return bit(cap);
    }
    if let Some(hex) = t.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16).unwrap_or_else(|e| panic!("{t}: {e}"));
    }
    match t.rsplit_once("::") {
        Some((path, name)) if name.chars().all(|c| c.is_ascii_uppercase() || c == '_') => {
            eval(&constant(path, name), serial, dev)
        }
        _ => panic!("a caps term this reader does not know: {t}"),
    }
}
