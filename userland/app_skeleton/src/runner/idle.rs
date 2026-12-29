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

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::{ipc_recv_from, mk_display_vsync_wait, mk_getpid};

use crate::discover::lookup_service;
use crate::input::InputKind;
use crate::log_line::{say, Line};

use super::dispatch::parse_delivery;
use super::idle_keys::said_at;

const CONTROL_LEN: usize = 8;
const CONTROL_MAGIC: u32 = u32::from_le_bytes(*b"NCTL");
const CONTROL_VERSION: u16 = 1;
const DESKTOP_SHELL: &[u8] = b"desktop_shell";
const OP_FOCUS_SELF: u16 = 1;
const SERVICE_INBOX: u64 = 0;
const RECV_BLOCK: u64 = 0;

/// Keys taken while no window is open, for idle_keys.rs.
static KEYS_TAKEN: AtomicU32 = AtomicU32::new(0);

pub(super) fn wait(rx: &mut [u8]) {
    loop {
        let mut sender = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], RECV_BLOCK, &mut sender, None);
        if n as usize == CONTROL_LEN {
            let frame = &rx[..CONTROL_LEN];
            let magic = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
            let version = u16::from_le_bytes([frame[4], frame[5]]);
            let op = u16::from_le_bytes([frame[6], frame[7]]);
            let sender_ok = match lookup_service(DESKTOP_SHELL) {
                Some(peer) => peer.pid == sender,
                None => false,
            };
            if magic == CONTROL_MAGIC
                && version == CONTROL_VERSION
                && op == OP_FOCUS_SELF
                && sender_ok
            {
                return;
            }
        }
        if n > 0 {
            key_taken(&rx[..(n as usize).min(rx.len())]);
        }
        let _ = mk_display_vsync_wait(0);
    }
}

/// A key in `frame` taken with no window open, said as idle_keys.rs rules.
fn key_taken(frame: &[u8]) {
    let Some(event) = parse_delivery(frame) else { return };
    if event.kind != InputKind::KeyDown {
        return;
    }
    let n = KEYS_TAKEN.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if said_at(n) {
        let line = Line::new(b"APP").text(b"pid ").num(i64::from(mk_getpid()));
        let _ = say(&line.text(b": ").num(i64::from(n)).text(b" keys came with no window open"));
    }
}
