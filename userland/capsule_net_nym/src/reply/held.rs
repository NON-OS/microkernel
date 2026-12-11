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

//! The part-built messages held while their fragments arrive: replies, and
//! mail other clients sealed to this client, each set named by the serial of
//! the session it is for, and every set of a closed session let go at once.

use spin::Mutex;

use super::Reassembly;

/// Replies being rebuilt from their fragments.
///
/// Many at once: an exit answers a page as dozens of messages sent back to
/// back, and their packets arrive interleaved. A set id is only trusted this
/// far because the fragment carrying it opened under one of the reply block
/// keys of the client, which nobody but the exit they were handed to can use,
/// and the set is named by the owner of that key as well.
pub static REPLIES: Mutex<Reassembly> = Mutex::new(Reassembly::new());

/// Messages being rebuilt apart from replies: their set ids are chosen by
/// the senders, not by this client, and each set is named by the session that
/// listened for unsolicited mail when its first fragment arrived.
pub static FORWARDED: Mutex<Reassembly> = Mutex::new(Reassembly::new());

/// Let go of every set held for the session with `serial`, and say how many.
pub fn forget(serial: u64) -> usize {
    let replies = REPLIES.lock().forget(serial);
    replies + FORWARDED.lock().forget(serial)
}
