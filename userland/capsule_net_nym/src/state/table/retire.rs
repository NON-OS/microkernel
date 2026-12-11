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

//! A session leaving the table, by any road (its own close, the reap of an
//! ended client, a reset): its key wiped, and everything held for its serial
//! let go at once.

use super::super::Session;

/// Wipe `session` and let go of what is held for it: the keys of the reply
/// blocks built for it, its part-built replies and mail, and the inbox if it
/// held that. A reply arriving later on one of its blocks opens under no key
/// and is dropped; nothing of it reaches any other session.
pub(super) fn retire(session: &mut Session) {
    session.zeroize();
    let serial = session.serial;
    crate::surb::forget_keys(serial);
    crate::reply::forget_sets(serial);
    crate::state::release_inbox(serial);
}
