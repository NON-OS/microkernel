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

//! The serial lines of the probe, and a pause on its own port.

use alloc::format;

use nonos_libc::slice::bytes::debug_line;

/// The service port of the probe, which it receives on only to wait.
#[cfg(feature = "devnet")]
pub(crate) const OWN_PORT: u64 = 5208;

pub(crate) fn say(text: &str) {
    let line = format!("[NOX-PROBE] {text}\n");
    let _ = debug_line(line.as_bytes());
}

#[cfg(feature = "devnet")]
pub(crate) fn pause(ms: u64) {
    let mut buf = [0u8; 16];
    let mut from = 0u32;
    let _ = nonos_libc::ipc_recv_from(OWN_PORT, &mut buf[..], ms, &mut from, None);
}
