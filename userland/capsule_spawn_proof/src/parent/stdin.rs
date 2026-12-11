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

//! A child reading the stdin its parent reads.

use super::run::BASE;
use crate::raw::{self, Files};

/// A grandchild reads the stdin of its parent. This side starts a middle copy
/// (raw MkProcSpawn, to grant it ProcessSpawn, which the manifest offers but
/// Command in std never asks for), feeds its stdin two lines and closes it.
/// The middle starts the echo copy with the defaults of std, inheriting stdin
/// and stdout. The two lines must come back from the stdout of the middle, and
/// the middle must exit 0, the status the echo itself exits with.
pub(super) fn inherited_stdin() -> Result<String, String> {
    const SENT: &[u8] = b"first line\nsecond line\n";
    let files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let start = [
        &b"\x01nonos-start/1"[..],
        b"cwd=/tmp/spawn_proof",
        b"\x01",
        b"spawn_proof",
        b"stdin-middle",
    ]
    .join(&0u8);
    let pid = files.spawn(raw::PROCESS_SPAWN, &start);
    if pid <= 0 {
        return Err(format!("spawn of the middle: {pid}"));
    }
    let pid = pid as u64;
    let fed = raw::call4(raw::MPIN, pid, SENT.as_ptr() as u64, SENT.len() as u64, 0);
    let closed = raw::call4(raw::MPIN, pid, SENT.as_ptr() as u64, 0, 0);
    if fed != SENT.len() as i64 || closed != 0 {
        return Err(format!("feeding the middle: {fed}, closing: {closed}"));
    }
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    let drain = |got: &mut Vec<u8>, buf: &mut [u8; 4096]| loop {
        let n = raw::call4(raw::MOUT, pid, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
        if n <= 0 {
            break;
        }
        got.extend_from_slice(&buf[..n as usize]);
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let code = loop {
        drain(&mut got, &mut buf);
        let rc = raw::call4(raw::MWAT, pid, 50, 0, 0);
        if rc != raw::ETIMEDOUT {
            break rc;
        }
        if std::time::Instant::now() > deadline {
            return Err(format!(
                "the middle had not exited after 60 s; read {:?}",
                String::from_utf8_lossy(&got)
            ));
        }
    };
    drain(&mut got, &mut buf);
    match (code, got.as_slice() == SENT) {
        (0, true) => Ok("two lines fed to a child reached its own child through an inherited stdin, and came back through the inherited stdout".into()),
        _ => Err(format!("middle exited {code}, printed {:?}", String::from_utf8_lossy(&got))),
    }
}
