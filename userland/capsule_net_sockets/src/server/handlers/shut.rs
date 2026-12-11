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

//! Which halves of a stream its owner has shut (SHUTDOWN). A shut read half
//! reads as the end of the stream at once, and what it was yet to read is
//! dropped; a shut write half takes no more bytes, which a send hears as a
//! connection gone (EPIPE). Forgotten when the socket closes.

use alloc::vec::Vec;

use spin::Mutex;

use crate::sockets::SocketKey;

/// The read half.
pub const READ: u8 = 1;
/// The write half.
pub const WRITE: u8 = 2;

static SHUT: Mutex<Vec<(SocketKey, u8)>> = Mutex::new(Vec::new());

fn same(a: SocketKey, b: SocketKey) -> bool {
    a.pid == b.pid && a.handle == b.handle
}

/// The halves of `key` shut so far.
pub fn halves(key: SocketKey) -> u8 {
    SHUT.lock().iter().find(|(k, _)| same(*k, key)).map_or(0, |(_, h)| *h)
}

/// Shut `half` of `key` too; a half shut stays shut.
pub fn shut(key: SocketKey, half: u8) {
    let mut all = SHUT.lock();
    match all.iter_mut().find(|(k, _)| same(*k, key)) {
        Some((_, h)) => *h |= half,
        None => all.push((key, half)),
    }
}

/// The halves SHUTDOWN `how` names, as Shutdown numbers them (0 read,
/// 1 write, 2 both), or None for another number.
pub fn halves_of(how: u8) -> Option<u8> {
    match how {
        0 => Some(READ),
        1 => Some(WRITE),
        2 => Some(READ | WRITE),
        _ => None,
    }
}

/// Forget the halves of a closing socket, so its handle starts whole again.
pub fn release(key: SocketKey) {
    SHUT.lock().retain(|(k, _)| !same(*k, key));
}
