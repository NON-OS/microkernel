// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What the kernel refuses: a page both writable and executable, a child
//! asking beyond its parent, and a tampered program.

use super::output::output;
use super::run::{BASE, CRYPTO};
use crate::raw::{self, Files};

/// No mapping may be writable and executable at once, whoever picks the
/// address; either alone is still given.
pub(super) fn write_exec_refused() -> Result<String, String> {
    const P: u64 = 4096;
    const READ: u64 = 0x1;
    const WRITE: u64 = 0x2;
    const EXEC: u64 = 0x4;
    for flags in [WRITE | EXEC, READ | WRITE | EXEC, READ | WRITE | EXEC | 0x100] {
        let rc = raw::call4(raw::MMAP, 0, P, flags, 0);
        if rc != raw::EINVAL {
            return Err(format!("flags {flags:#x}: {rc}, not EINVAL"));
        }
    }
    let rw = raw::call4(raw::MMAP, 0, 2 * P, READ | WRITE, 0);
    if rw <= 0 {
        return Err(format!("read-write: {rw}"));
    }
    let rw = rw as u64;
    let rc = raw::call4(raw::MMAP, rw, 2 * P, READ | WRITE | EXEC, 0);
    if rc != raw::EINVAL {
        return Err(format!("write and execute at a named address: {rc}, not EINVAL"));
    }
    if raw::call4(raw::MUMP, rw, 2 * P, 0, 0) != 0 {
        return Err("munmap of the read-write range".into());
    }
    let rx = raw::call4(raw::MMAP, 0, P, READ | EXEC, 0);
    if rx <= 0 {
        return Err(format!("read-execute alone: {rx}"));
    }
    if raw::call4(raw::MUMP, rx as u64, P, 0, 0) != 0 {
        return Err("munmap of the read-execute page".into());
    }
    Ok("write with execute refused, at any address; read-write and read-execute each given".into())
}

/// Crypto is in the optional set of the manifest but not held by the parent.
pub(super) fn beyond_parent() -> Result<String, String> {
    let files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let rc = files.spawn(CRYPTO, b"spawn_proof\0child");
    if rc == raw::EPERM {
        Ok("asking Crypto for the child: EPERM".into())
    } else {
        Err(format!("asking Crypto for the child returned {rc}"))
    }
}

/// One byte of the image flipped: the payload no longer measures to the
/// signed hash.
pub(super) fn tampered() -> Result<String, String> {
    let mut files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let at = files.elf.len() / 2;
    files.elf[at] ^= 0x01;
    let rc = files.spawn(0, b"spawn_proof\0child");
    if rc == raw::EACCES {
        Ok(format!("byte {at} flipped: EACCES"))
    } else {
        Err(format!("tampered image returned {rc}"))
    }
}

/// A child without LocalSign runs a copy of its own image with no
/// certificate, and the same copy with a byte flipped (copy_form.rs).
pub(super) fn copy_form() -> Result<String, String> {
    let files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let start =
        [&b"\x01nonos-start/1"[..], b"cwd=/tmp/spawn_proof", b"\x01", b"spawn_proof", b"copy"]
            .join(&0u8);
    let pid = files.spawn(raw::PROCESS_SPAWN, &start);
    if pid <= 0 {
        return Err(format!("spawn of the child: {pid}"));
    }
    let (code, said) = output(pid as u64, 60).map_err(|said| {
        format!("the child had not exited after 60 s; read {:?}", String::from_utf8_lossy(&said))
    })?;
    let said = String::from_utf8_lossy(&said).trim().to_string();
    if code == 0 {
        Ok(said)
    } else {
        Err(format!("child exited {code}: {said}"))
    }
}
