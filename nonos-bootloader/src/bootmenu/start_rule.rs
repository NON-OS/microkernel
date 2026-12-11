// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Which way a boot starts: quietly, with the menu one key away, or with the
//! menu first. Alone, with no firmware call, so the host proofs mount it.

use crate::loader::file::BootDevice;

/// How the boot starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// The quiet screen; verification starts at once, and a key pressed at
    /// any time before the handoff opens the menu once the checks are done.
    Quiet,
    /// The menu, with its countdown, before anything is checked.
    MenuFirst,
}

/*
 * A loader built with quiet-boot, for release media, starts quietly from
 * every disk. Otherwise an installed machine starts quietly: it boots from
 * its internal disk and the person at it chose that system long ago, while
 * a stick, or a disk the loader cannot name (a virtual machine, an SD card),
 * shows the menu first, since installing and the other entries are the
 * point of booting it. A boot after a refused one always shows the menu
 * first, so the person can choose another entry before the same refusal
 * comes round again.
 */
pub fn start_for(boot: BootDevice, refused_last: bool, quiet_everywhere: bool) -> Start {
    match (boot, refused_last, quiet_everywhere) {
        (_, true, _) => Start::MenuFirst,
        (BootDevice::InternalDisk, false, _) | (_, false, true) => Start::Quiet,
        _ => Start::MenuFirst,
    }
}

/// Whether this loader was built for release media that start quietly from
/// every disk (the quiet-boot feature).
pub const QUIET_EVERYWHERE: bool = cfg!(feature = "quiet-boot");
