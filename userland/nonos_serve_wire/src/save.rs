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

//! The shell's "save now" to the Linux personality's run role
//! (`app.linux.run`): once the screen is locked and before Power Off, the
//! run's kept home is put on the disk whole. The shell waits no longer
//! than the wait its reason names and goes on whatever comes back, so a
//! personality that hangs holds up neither. Only the shell is answered: a
//! frame from anyone else saves nothing. Eight bytes each way:
//!
//! `magic "NSV1" | byte u8 | 0 u8 | 0 u16`
//!
//! The request's byte is why (`WHY_LOCK`, `WHY_POWER_OFF`); the reply's is
//! what came of it (`SAVED`, `NOTHING_KEPT`, `NOT_SAVED`, `NOT_ASKED`).

pub const SAVE_MAGIC: [u8; 4] = *b"NSV1";
pub const SAVE_LEN: usize = 8;

pub const WHY_LOCK: u8 = 1;
pub const WHY_POWER_OFF: u8 = 2;

/// The kept home is on the disk as it is now.
pub const SAVED: u8 = 0;
/// The run keeps no home.
pub const NOTHING_KEPT: u8 = 1;
/// The save did not finish; what the disk held before stays.
pub const NOT_SAVED: u8 = 2;
/// Not the shell's frame, or not one that reads.
pub const NOT_ASKED: u8 = 3;

/// The longest the shell waits for a save: a lock is already up, and Power
/// Off is asked for and goes on after it.
pub const LOCK_MS: u64 = 2_000;
pub const POWER_OFF_MS: u64 = 5_000;
const _: () = assert!(LOCK_MS <= POWER_OFF_MS && POWER_OFF_MS <= 5_000);

fn frame(byte: u8) -> [u8; SAVE_LEN] {
    let mut out = [0u8; SAVE_LEN];
    out[..4].copy_from_slice(&SAVE_MAGIC);
    out[4] = byte;
    out
}

/// Whether `frame` is one of this wire's, read or not.
pub fn is_save(frame: &[u8]) -> bool {
    frame.get(..4) == Some(&SAVE_MAGIC[..])
}

/// The byte of a frame of this wire that reads, or None.
fn byte_of(f: &[u8]) -> Option<u8> {
    (f.len() == SAVE_LEN && is_save(f) && f.get(5..SAVE_LEN) == Some(&[0, 0, 0][..]))
        .then_some(f[4])
}

pub fn save_request(why: u8) -> [u8; SAVE_LEN] {
    frame(why)
}

/// Why a request asks, when it reads.
pub fn why_of(frame: &[u8]) -> Option<u8> {
    byte_of(frame).filter(|w| matches!(*w, WHY_LOCK | WHY_POWER_OFF))
}

/// What a reply says came of the save, when it reads.
pub fn saved_of(reply: &[u8]) -> Option<u8> {
    byte_of(reply).filter(|s| *s <= NOT_ASKED)
}

/// The wait for a save asked for `why`.
pub fn wait_ms(why: u8) -> u64 {
    match why {
        WHY_POWER_OFF => POWER_OFF_MS,
        _ => LOCK_MS,
    }
}

/// The reply to `request`: `save` is done, with why it was asked, only
/// when the request reads and came from the shell (`from_shell`, as the
/// kernel names its sender).
pub fn answer(request: &[u8], from_shell: bool, save: impl FnOnce(u8) -> u8) -> [u8; SAVE_LEN] {
    match why_of(request) {
        Some(why) if from_shell => frame(save(why)),
        _ => frame(NOT_ASKED),
    }
}
