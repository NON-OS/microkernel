// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The suite as one file (tools/nonos_wasm_spec/bundle.py): MAGIC, then per
//! file its name length, the name, its length and its bytes, each length a
//! little-endian u32, in name order.

const MAGIC: &[u8] = b"NONOS-WASM-SPEC 1\n";

/// (name, bytes) for every file, in the order of the bundle.
pub fn read(blob: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut at = blob.strip_prefix(MAGIC).ok_or("not a spec bundle")?;
    let mut out = Vec::new();
    while !at.is_empty() {
        let (name, rest) = take(at)?;
        let name = String::from_utf8(name.to_vec()).map_err(|_| "a name that is not UTF-8")?;
        let (bytes, rest) = take(rest).map_err(|e| format!("{name}: {e}"))?;
        out.push((name, bytes.to_vec()));
        at = rest;
    }
    Ok(out)
}

fn take(at: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let len = at.get(..4).ok_or("cut short")?;
    let n = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    let rest = &at[4..];
    match rest.len() >= n {
        true => Ok(rest.split_at(n)),
        false => Err("cut short".into()),
    }
}
