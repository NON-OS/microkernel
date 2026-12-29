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

//! The mark Settings leaves to have the "Installed software" question put
//! again at the next start (policy_proto setup_record/ask.rs). Setup reads it
//! once the kept answers have loaded, asks that one question when this
//! machine does not run installed software already, and clears the mark
//! once the question is answered or closed. The mark grants nothing: only
//! "Also software installed here", chosen on the question, does.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;
use nonos_policy_proto::setup_record::{asks_software, ASK_CLEARED, ASK_DIR, ASK_SOFTWARE_PATH};

/// Why a boot that kept its answers asks the question again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The consent kept on this disk no longer holds (`restore`).
    Refused,
    /// The person asked for it in Settings.
    Marked,
}

/// Whether the kept boot asks, and why: a refused consent first, then a mark,
/// which asks nothing on a machine already running installed software.
pub fn why(refused: bool, allowed: bool, marked: bool) -> Option<Why> {
    match (refused, allowed, marked) {
        (true, _, _) => Some(Why::Refused),
        (false, false, true) => Some(Why::Marked),
        _ => None,
    }
}

/// Whether the mark is on the disk. One byte past the mark is read, so a
/// longer file asks nothing.
pub fn marked() -> bool {
    let len = (ASK_CLEARED.len() + 1) as u32;
    vfs::read_file(mk_getpid(), ASK_SOFTWARE_PATH, len).is_ok_and(|raw| asks_software(&raw))
}

/// Clear the mark, kept as cleared across starts. A mark loaded from an
/// earlier start belongs to nobody, so it is unlinked and written afresh, as
/// the consent token is (`apply::store`). True when the clear was kept.
pub fn clear() -> bool {
    let pid = mk_getpid();
    let _ = vfs::unlink(pid, ASK_SOFTWARE_PATH);
    let _ = vfs::mkdir(pid, b"/nonos");
    let _ = vfs::mkdir(pid, ASK_DIR);
    vfs::write_file(pid, ASK_SOFTWARE_PATH, &ASK_CLEARED).is_ok()
        && vfs::persist(pid, ASK_SOFTWARE_PATH).is_ok()
}
