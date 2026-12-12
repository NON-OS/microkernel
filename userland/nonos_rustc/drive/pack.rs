// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The files rustc-test carries, in the pack of tools/nonos_ruby/pack.py:
//! MAGIC, then for each file a 4-byte little-endian name length, the name,
//! a 4-byte little-endian size and the bytes, and a name length of 0 at the
//! end. A name is relative, no part empty, "." or "..". Each is written
//! under the work directory, unless the same bytes are already there, and
//! a program is given its execute bits (mode.rs).

use std::fs;
use std::path::Path;

use crate::mode;

const MAGIC: &[u8] = b"NRTPACK1";

static PACK: &[u8] = include_bytes!(env!("RUSTC_TEST_PACK"));

fn safe(name: &str) -> bool {
    !name.is_empty()
        && name.len() < 256
        && !name.starts_with('/')
        && name.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn le32(b: &[u8], at: usize) -> Result<(usize, usize), String> {
    let four = b.get(at..at + 4).ok_or("the pack ends inside a length")?;
    let n = u32::from_le_bytes([four[0], four[1], four[2], four[3]]);
    Ok((n as usize, at + 4))
}

/// Every (name, bytes) of `pack`, or why the pack is refused.
pub fn files(pack: &[u8]) -> Result<Vec<(&str, &[u8])>, String> {
    if !pack.starts_with(MAGIC) {
        return Err("not a pack".into());
    }
    let mut out = Vec::new();
    let mut at = MAGIC.len();
    loop {
        let (len, next) = le32(pack, at)?;
        if len == 0 {
            return Ok(out);
        }
        let raw = pack.get(next..next + len).ok_or("the pack ends inside a name")?;
        let name = std::str::from_utf8(raw).map_err(|_| "a name that is not UTF-8")?;
        if !safe(name) {
            return Err(format!("a name the runner does not write: {name}"));
        }
        let (size, start) = le32(pack, next + len)?;
        let data = pack.get(start..start + size).ok_or("the pack ends inside a file")?;
        out.push((name, data));
        at = start + size;
    }
}

/// The carried files written under `work`; returns how many were written.
pub fn unpack(work: &Path) -> Result<usize, String> {
    let mut written = 0;
    for (name, data) in files(PACK)? {
        let path = work.join(name);
        if !fs::read(&path).is_ok_and(|have| have == data) {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
            written += 1;
        }
        mode::set(&path, name)?;
    }
    Ok(written)
}
