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

//! A child's stdout read through raw MkProcOutput with a buffer far smaller
//! than its lines: the kernel hands a long line over in parts.

use std::process::{Command, Stdio};

use crate::parent::SELF;
use crate::raw;

/// The child's stdout read with MkProcOutput straight, through a 16-byte
/// buffer: each 128-byte line comes in eight parts and none of it is lost.
/// The kernel used to hand back what fit and drop the rest of the line.
pub(super) fn parts() -> Result<String, String> {
    use crate::split::{line, CODE, OUT_LINES};
    let mut child = Command::new(SELF)
        .arg("split")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id() as u64;
    let want: Vec<u8> = (0..OUT_LINES).flat_map(|i| line("O", i)).collect();
    let mut got = Vec::with_capacity(want.len());
    let mut small = [0u8; 16];
    let mut reads = 0usize;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut exited = false;
    while got.len() < want.len() {
        let n = raw::call4(raw::MOUT, pid, small.as_mut_ptr() as u64, small.len() as u64, 0);
        if n > 0 {
            if n as usize > small.len() {
                return Err(format!("a read returned {n} bytes into a 16-byte buffer"));
            }
            got.extend_from_slice(&small[..n as usize]);
            reads += 1;
            continue;
        }
        if n < 0 {
            return Err(format!("MkProcOutput gave {n} after {} bytes", got.len()));
        }
        if exited || std::time::Instant::now() > deadline {
            break;
        }
        exited = matches!(child.try_wait(), Ok(Some(_)));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let status = child.wait().map_err(|e| format!("wait: {e}"))?;
    if got != want {
        let at = got.iter().zip(&want).position(|(a, b)| a != b);
        return Err(format!("{} of {} bytes; first difference at {at:?}", got.len(), want.len()));
    }
    match status.code() {
        Some(CODE) => Ok(format!("{} bytes in {reads} reads of at most 16, none lost", got.len())),
        code => Err(format!("child exit {code:?}")),
    }
}
