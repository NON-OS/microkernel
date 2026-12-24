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

//! The rest: no service answers, no app store, no log; no battery unless a
//! test sets one on its thread; a yield or an idle returns at once; a hash
//! or a random draw is refused.

use std::cell::Cell;

const ENOSYS: i64 = -38;
const ENODEV: i64 = -19;

pub fn mk_yield() -> i64 {
    0
}
pub fn mk_idle_ms(_ms: u64) -> i64 {
    0
}
pub fn mk_ipc_call(_: u64, _: *const u8, _: usize, _: *mut u8, _: usize) -> i64 {
    -110
}
pub fn mk_ipc_send_to_pid(_pid: u32, _buf: *const u8, _len: usize) -> i64 {
    -3
}
pub fn mk_ipc_send(_endpoint: u64, _buf: *const u8, _len: usize) -> i64 {
    -3
}
std::thread_local! {
    static BATTERY: Cell<i64> = const { Cell::new(ENODEV) };
}

/// What the battery calls answer on this thread from now on: the state
/// form's word (charge in the low byte, present, charging and charger bits
/// above it), or an errno; no battery until a test sets one.
pub fn set_battery_state(rc: i64) {
    BATTERY.with(|b| b.set(rc));
}

pub fn mk_battery_status() -> i64 {
    match BATTERY.with(Cell::get) {
        rc if rc < 0 => rc,
        rc => rc & 0xFF,
    }
}
pub fn mk_battery_state() -> i64 {
    BATTERY.with(Cell::get)
}
pub fn mk_log_tail(_out: &mut [u8]) -> i64 {
    0
}
pub fn mk_debug(_buf: *const u8, _len: usize) -> i64 {
    0
}
pub fn crypto_hash(
    _algo: u64,
    _data: *const u8,
    _len: usize,
    _out: *mut u8,
    _out_len: usize,
) -> i64 {
    ENOSYS
}
pub fn mk_spawn_instance(_name: &[u8]) -> i64 {
    ENOSYS
}
pub fn mk_ipc_reply(_dest_pid: u32, _buf: *const u8, _len: usize) -> i64 {
    0
}
pub fn mk_ipc_recv_from(_: u64, _: *mut u8, _: usize, _: u64, _: *mut u32) -> i64 {
    -110
}
/// The same bytes on every run, in a scene that has workers; no other asks.
pub fn crypto_random(out: *mut u8, len: usize) -> i64 {
    if !crate::scene::get(|s| s.workers) {
        return ENOSYS;
    }
    // SAFETY: the caller hands `len` writable bytes at `out`, as the real
    // call requires.
    (0..len).for_each(|i| unsafe { crate::user_mem::put(out as usize + i, i as u8 ^ 0x5A) });
    len as i64
}
