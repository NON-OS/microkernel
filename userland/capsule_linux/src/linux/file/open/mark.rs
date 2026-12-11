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

//! `mark`: sets FD_CLOEXEC on the descriptor an open returned, once its number is known.

/*
 * The mark a descriptor carries of how it was opened, and the directory
 * a relative name starts from.
 */

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

/*
 * O_CLOEXEC is a property of the descriptor, not of the open, so it is set
 * once the number is known rather than threaded through every one of the
 * paths above.
 */
pub(crate) fn mark(guest: &mut Guest, got: u64, on: bool) {
    if let Some(slot) = errno::slot(got).filter(|_| on) {
        if let Some(fd) = guest.fds.get_mut(slot) {
            fd.cloexec = true;
        }
    }
}
