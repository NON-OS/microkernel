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

/* How long the full-screen loop waits for a key before it goes on. */

use nonos_brand::screen::commits::RETRY_MS;

const GRAB_RETRY_MS: u64 = 100;
const BUSY_WAIT_MS: u64 = 1;
/* A receive with no deadline: nothing moves until a key does. */
const BLOCK: u64 = 0;
/* While the disk list waits for a disk, often enough to look on time. */
const WATCH_WAIT_MS: u64 = 250;

/// What the loop still has to do with no key pressed.
#[derive(Clone, Copy, Default)]
pub struct Due {
    /// A disk is being written or read back.
    pub busy: bool,
    /// The keyboard is not held yet.
    pub keyboard: bool,
    /// The compositor missed a commit.
    pub commit: bool,
    /// The disks are looked at again, or the picture is still to be read.
    pub watch: bool,
}

pub fn wait_ms(due: Due) -> u64 {
    match due {
        Due { busy: true, .. } => BUSY_WAIT_MS,
        Due { keyboard: true, .. } => GRAB_RETRY_MS,
        Due { commit: true, .. } => RETRY_MS,
        Due { watch: true, .. } => WATCH_WAIT_MS,
        _ => BLOCK,
    }
}
