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

//! The serial lines of the probe, its report among them, its clock, and a pause
//! on its own port.

use alloc::format;

use nonos_libc::{mk_debug, mk_ipc_recv_from, mk_time_millis};

use crate::listen::Heard;

/// The service port of the probe, which it receives on only to wait.
pub(crate) const OWN_PORT: u64 = 4454;

pub(crate) fn say(text: &str) {
    let line = format!("[LAB-PROBE] {text}\n");
    let _ = mk_debug(line.as_ptr(), line.len());
}

pub(crate) fn now() -> i64 {
    mk_time_millis()
}

pub(crate) fn pause(ms: u64) {
    let mut buf = [0u8; 16];
    let mut from = 0u32;
    let _ = mk_ipc_recv_from(OWN_PORT, buf.as_mut_ptr(), buf.len(), ms, &mut from);
}

/// Say what was heard.
pub(crate) fn report(host: [u8; 4], heard: Heard) {
    let Heard { open, closed, foreign, frames } = heard;
    let [a, b, c, d] = host;
    say(&format!("{a}.{b}.{c}.{d} open {open:?} closed {closed:?}"));
    say(&format!("captured {frames} frames, {foreign} with an end outside the lab"));
    say(if foreign == 0 {
        "done: the lab segment only"
    } else {
        "done: FRAMES FROM OUTSIDE THE LAB"
    });
}
