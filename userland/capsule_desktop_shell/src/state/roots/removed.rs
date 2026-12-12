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

//! Whether a removal waits to reach the disk: a root of the list the disk
//! holds that the newer list the keyring offers no longer has. Until the
//! newer list is saved, the next boot restores the list on the disk, and
//! that root with it. The roots are read only to choose the words of a
//! toast; nothing is trusted from them, and the kernel seal stays the only
//! check of a list. The layout is that of the kernel
//! (src/security/dev_roots/sealed_rule.rs): magic and generation, the
//! count at byte 16, then entries from byte 17, each starting with its
//! root.

use super::seen::Seen;

const COUNT_AT: usize = 16;
const HEAD: usize = 8 + 8 + 1;
/// Root, caps, release, the name length and a name of up to 32 bytes.
const ENTRY_LEN: usize = 32 + 8 + 8 + 1 + 32;

/// The roots `list` names, as far as its bytes reach.
fn roots(list: &[u8]) -> impl Iterator<Item = &[u8]> {
    let n = list.get(COUNT_AT).map_or(0, |&c| usize::from(c));
    (0..n).map_while(move |i| list.get(HEAD + i * ENTRY_LEN..HEAD + i * ENTRY_LEN + 32))
}

/// Whether `offered` lacks a root of the list `on_disk`: a root removed
/// since the last list saved, which comes back at the restart.
pub fn removal_waits(on_disk: &Seen, offered: &[u8]) -> bool {
    let Seen::List(disk) = on_disk else {
        return false;
    };
    roots(disk).any(|r| !roots(offered).any(|o| o == r))
}
