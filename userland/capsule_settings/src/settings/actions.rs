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

//! What an action row does. The lock screen's passphrase row asks the shell
//! to open its own prompt, in its trusted band: the passphrase is typed
//! there, checked by the keyring, and never passes through Settings. The
//! installed software row leaves a mark for setup and grants nothing.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;
use nonos_policy_proto::setup_record::{asks_software, ASK_DIR, ASK_MARK, ASK_SOFTWARE_PATH};

use crate::settings::access::shell::{call, OP_LOCK_PROMPT, OP_LOCK_STANDING};
use crate::settings::schema::rows::Action;
use crate::settings::state::status::StatusKind;
use crate::settings::state::State;

pub fn run(state: &mut State, action: Action) {
    match action {
        Action::LockPassphrase => match call(OP_LOCK_PROMPT, &[], &mut []) {
            Ok(()) => state.status.set(StatusKind::Idle, b"the passphrase prompt is open"),
            Err(_) => state.status.set(StatusKind::Error, b"the desktop did not open the prompt"),
        },
        Action::AskInstalledSoftware => {
            state.ask_marked = mark();
            match state.ask_marked {
                true => state.status.set(StatusKind::Idle, b"setup asks at the next start"),
                false => state.status.set(StatusKind::Error, b"the request was not kept on disk"),
            }
        }
    }
}

/// Leave the mark, kept across starts: one byte, which asks and holds no
/// answer. A mark loaded from an earlier start belongs to nobody, so it is
/// unlinked and written afresh. True when it was kept.
fn mark() -> bool {
    let pid = mk_getpid();
    let _ = vfs::unlink(pid, ASK_SOFTWARE_PATH);
    let _ = vfs::mkdir(pid, b"/nonos");
    let _ = vfs::mkdir(pid, ASK_DIR);
    vfs::write_file(pid, ASK_SOFTWARE_PATH, &ASK_MARK).is_ok()
        && vfs::persist(pid, ASK_SOFTWARE_PATH).is_ok()
}

/// Whether the mark is on disk now; a mark setup cleared reads as none.
pub fn ask_marked() -> bool {
    let len = (ASK_MARK.len() + 1) as u32;
    vfs::read_file(mk_getpid(), ASK_SOFTWARE_PATH, len).is_ok_and(|raw| asks_software(&raw))
}

/// Whether the shell says a passphrase is set; None when it did not answer.
pub fn lock_set() -> Option<bool> {
    let mut out = [0u8; 4];
    call(OP_LOCK_STANDING, &[], &mut out).ok().map(|()| u32::from_le_bytes(out) == 1)
}
