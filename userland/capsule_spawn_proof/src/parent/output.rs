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

//! What a child started by raw MkProcSpawn printed, and how it exited.

use crate::raw;

/// The exit code of child `pid` and all it printed, read until it exits;
/// what it printed when it has not exited within `secs`.
pub fn output(pid: u64, secs: u64) -> Result<(i64, Vec<u8>), Vec<u8>> {
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    let drain = |got: &mut Vec<u8>, buf: &mut [u8; 4096]| loop {
        let n = raw::call4(raw::MOUT, pid, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
        if n <= 0 {
            break;
        }
        got.extend_from_slice(&buf[..n as usize]);
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let code = loop {
        drain(&mut got, &mut buf);
        let rc = raw::call4(raw::MWAT, pid, 50, 0, 0);
        if rc != raw::ETIMEDOUT {
            break rc;
        }
        if std::time::Instant::now() > deadline {
            return Err(got);
        }
    };
    drain(&mut got, &mut buf);
    Ok((code, got))
}
