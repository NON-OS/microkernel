// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The suite JSON, the bundle and the patterns of the blacklist.

use crate::{bundle, json, suite::glob};

#[test]
fn json_as_the_suite_writes_it() {
    let doc = json::parse(
        r#"{"source_filename": "dir/names.wast", "commands": [
            {"type": "assert_return", "line": 12, "action": {"type": "invoke",
             "field": "\u0000\u001f\"\\x\ud83d\ude00", "args": [{"type": "i32", "value": "1"}]},
             "expected": [], "flag": true, "none": null, "x": -1.5e3}]}"#,
    )
    .expect("parses");
    assert_eq!(doc.text("source_filename"), "dir/names.wast");
    let cmd = &doc.get("commands").expect("commands").items()[0];
    assert_eq!(cmd.get("line").and_then(json::Json::int), Some(12));
    let field = cmd.get("action").expect("action").text("field");
    assert_eq!(field, "\u{0}\u{1f}\"\\x\u{1f600}");
    assert_eq!(cmd.text("missing"), "");
    assert!(json::parse("{\"a\": 1} x").is_err());
    assert!(json::parse("[1, 2").is_err());
    assert_eq!(json::parse("\"\\ud800x\"").expect("lone surrogate").str(), Some("\u{fffd}x"));
}

fn entry(name: &str, bytes: &[u8]) -> Vec<u8> {
    let mut v = (name.len() as u32).to_le_bytes().to_vec();
    v.extend_from_slice(name.as_bytes());
    v.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    v.extend_from_slice(bytes);
    v
}

#[test]
fn bundle_read_and_refused() {
    let mut blob = b"NONOS-WASM-SPEC 1\n".to_vec();
    blob.extend(entry("a.json", b"{}"));
    blob.extend(entry("a.0.wasm", b"\0asm\x01\0\0\0"));
    let files = bundle::read(&blob).expect("reads");
    assert_eq!(files.len(), 2);
    assert_eq!(files[1], ("a.0.wasm".to_string(), b"\0asm\x01\0\0\0".to_vec()));
    assert!(bundle::read(&blob[..blob.len() - 1]).is_err());
    assert!(bundle::read(b"NONOS-WASM-SPEC 2\n").is_err());
}

#[test]
fn blacklist_patterns_match_as_fnmatch() {
    let p = "float_exprs.wast:* f32.nonarithmetic_nan_bitpattern*";
    assert!(glob(p, "float_exprs.wast:12 float_exprs.3.wasm f32.nonarithmetic_nan_bitpattern(1)"));
    assert!(!glob(p, "float_exprs.wast:12 float_exprs.3.wasm f64.nonarithmetic_nan_bitpattern(1)"));
    assert!(glob("imports.wast:*", "imports.wast:1 m.wasm f()"));
    assert!(!glob("imports.wast:*", "x imports.wast:1"));
    let names = "names.wast:* *.wasm \\x00*";
    assert!(glob(names, "names.wast:5 names.2.wasm \\x00()"));
    assert!(!glob(names, "names.wast:5 names.2.wasm \\x61()"));
    assert!(glob("ab", "ab") && !glob("ab", "abc") && glob("a*b*c", "aXbYbc"));
}
