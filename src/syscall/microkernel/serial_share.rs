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

//! What a program writes to the serial console, MkDebug and a stdout
//! mirrored there alike, echoed within the share of its thread group
//! (serial_share/quota.rs): a program writing without end loses its own
//! bytes past the share, never the lines of another.

mod quota;

use quota::{Echo, Quota};
use spin::Mutex;

static QUOTA: Mutex<Quota> = Mutex::new(Quota::new());

/// `bytes`, written by a thread of the program `group`, to serial, within
/// that program's share.
pub(super) fn echo(group: u32, bytes: &[u8]) {
    let now = crate::time::timestamp_millis();
    let admitted = QUOTA.lock().admit(group, bytes.len(), now);
    match admitted {
        Echo::Write => crate::sys::serial::passthrough(bytes),
        Echo::After(over, held) => {
            let mut l = crate::sys::serial::Line::new();
            l.str(b"[SERIAL] program ").dec(u64::from(over)).str(b" past its share: ");
            l.dec(held).str(b" bytes not echoed").end();
            crate::sys::serial::passthrough(bytes);
        }
        Echo::Not => {}
    }
}

/// The thread group of `pid`, which a share is kept for.
pub(super) fn group_of(pid: u32) -> u32 {
    crate::process::with_process(pid, |p| p.thread_group_id()).unwrap_or(pid)
}
