// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pack of `tools/nonos_ruby/pack.py` read as a stream: MAGIC, then for
//! each file a 4-byte little-endian name length, the name, a 4-byte
//! little-endian size and the bytes, and a name length of 0 at the end. A
//! name is relative, no part empty, "." or "..". Each file is written as it
//! is read, so no copy of the pack is held in memory.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

const MAGIC: &[u8; 8] = b"NRTPACK1";
const NAME_MAX: u32 = 255;

fn safe(name: &str) -> bool {
    !name.starts_with('/') && name.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn le32(src: &mut impl Read, what: &str) -> Result<u32, String> {
    let mut four = [0u8; 4];
    src.read_exact(&mut four).map_err(|e| format!("the pack ends inside {what}: {e}"))?;
    Ok(u32::from_le_bytes(four))
}

/// Write every file of the pack read from `src` under `work`, each by an
/// exclusive create; returns how many. The stream must end at the end of
/// the pack, which is where a compressed stream checks its sum.
///
/// # Errors
///
/// What failed and where: a cut or padded stream, a name that is unsafe or
/// already written, or the write of a file.
pub fn unpack(mut src: impl Read, work: &Path) -> Result<usize, String> {
    let mut magic = [0u8; 8];
    src.read_exact(&mut magic).map_err(|e| format!("not a pack: {e}"))?;
    if &magic != MAGIC {
        return Err("not a pack".into());
    }
    let mut written = 0;
    loop {
        let len = le32(&mut src, "a name length")?;
        if len == 0 {
            break;
        }
        if len > NAME_MAX {
            return Err(format!("a name of {len} bytes"));
        }
        let mut raw = vec![0u8; len as usize];
        src.read_exact(&mut raw).map_err(|e| format!("the pack ends inside a name: {e}"))?;
        let name = String::from_utf8(raw).map_err(|_| "a name that is not UTF-8".to_string())?;
        if !safe(&name) {
            return Err(format!("a name the runner does not write: {name}"));
        }
        let size = u64::from(le32(&mut src, "a size")?);
        let path = work.join(&name);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let mut file = File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let copied = io::copy(&mut (&mut src).take(size), &mut file)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if copied != size {
            return Err(format!("the pack ends inside {name}"));
        }
        written += 1;
    }
    let mut rest = [0u8; 1];
    match src.read(&mut rest) {
        Ok(0) => Ok(written),
        Ok(_) => Err("bytes after the end of the pack".into()),
        Err(e) => Err(format!("the pack does not end cleanly: {e}")),
    }
}

#[cfg(test)]
#[path = "unpack_tests.rs"]
mod tests;
