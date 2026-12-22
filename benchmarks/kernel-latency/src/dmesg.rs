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
//! The kernel log of a Linux guest boot, printed by init after its boot
//! line: the kernel keeps every message with its time in its log buffer
//! whatever `loglevel` lets onto the console, so a boot figure that moves
//! between runs can be read against where its time went (initramfs
//! unpacking, device probes, the wait for entropy).

use crate::raw::syscall4;

const SYS_SYSLOG: u64 = 103;
const SYSLOG_ACTION_READ_ALL: u64 = 3;
const SYSLOG_ACTION_SIZE_BUFFER: u64 = 10;

/// The whole log buffer, or the negative errno of the call that failed.
pub fn read() -> Result<String, i64> {
    // SAFETY: SIZE_BUFFER takes no buffer and returns the buffer length.
    let size = unsafe { syscall4(SYS_SYSLOG, SYSLOG_ACTION_SIZE_BUFFER, 0, 0, 0) };
    if size < 0 {
        return Err(size);
    }
    let mut buf = vec![0u8; size as usize];
    // SAFETY: READ_ALL writes at most `len` bytes into `buf`, which lives
    // across the call, and returns how many it wrote.
    let n = unsafe {
        syscall4(SYS_SYSLOG, SYSLOG_ACTION_READ_ALL, buf.as_mut_ptr() as u64, buf.len() as u64, 0)
    };
    if n < 0 {
        return Err(n);
    }
    buf.truncate(n as usize);
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Each line of `log` as the run prints it, apart from the latency lines.
pub fn lines(log: &str) -> Vec<String> {
    log.lines().map(|l| format!("LINUX dmesg {l}")).collect()
}
