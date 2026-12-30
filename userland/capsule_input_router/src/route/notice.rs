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
//! The shell told that an unauthenticated Bluetooth device was refused on
//! the secure path. The notice is a delivery whose envelope flags
//! carry NOTICE_UNPROVEN and whose event is no event (NOTICE_KIND), so a
//! receiver that reads only the event drops it as a kind it does not know.
//! It goes to the shell alone, which believes the frames of only the router.
//! The same envelope tells the shell of the auto-lock and of held keys the
//! router gave up.

use nonos_libc::{ipc_send_to_pid, InputEvent};

use crate::protocol::{
    encode_delivery, DELIVERY_LEN, NOTICE_IDLE_LOCK, NOTICE_KEYS_GIVEN_UP, NOTICE_KIND,
    NOTICE_UNPROVEN,
};

/// Whether the notice reached `shell`.
pub(super) fn tell_shell(shell: u32) -> bool {
    notice(shell, NOTICE_UNPROVEN)
}

/// The auto-lock notice: the shell locks if a passphrase is set.
pub fn tell_idle_lock(shell: u32) -> bool {
    notice(shell, NOTICE_IDLE_LOCK)
}

/// Held keys given up (route/focus_hold.rs): `now` since the last notice,
/// `total` in all. The router writes no log; the shell says it.
pub fn tell_keys_given_up(shell: u32, now: u32, total: u32) -> bool {
    let event = InputEvent { code: now, x: total as i32, ..notice_event() };
    send(shell, NOTICE_KEYS_GIVEN_UP, &event)
}

fn notice_event() -> InputEvent {
    InputEvent { kind: NOTICE_KIND, ..InputEvent::default() }
}

fn notice(shell: u32, code: u16) -> bool {
    send(shell, code, &notice_event())
}

fn send(shell: u32, code: u16, event: &InputEvent) -> bool {
    if shell == 0 {
        return false;
    }
    let mut frame = [0u8; DELIVERY_LEN];
    encode_delivery(&mut frame, event, None);
    frame[6..8].copy_from_slice(&code.to_le_bytes());
    ipc_send_to_pid(shell, &frame) >= 0
}
