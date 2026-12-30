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

//! The shell's save now, when the input pump took it: before the guest has
//! listened nothing is served, so the input pump is the one reader of the
//! inbox, and the save, not being input, fell to the focus notice and was
//! dropped; the shell waited out the lock or Power Off without it. Answered
//! here as the serve loop answers it (pump.rs), to the shell alone.

use nonos_libc::ipc_reply;
use nonos_serve_wire::save::{answer, is_save, SAVE_LEN};

/// The desktop shell, the one sender a save now is answered for.
pub(super) const SHELL: &[u8] = b"desktop_shell";

/// Whether `frame`, from `sender`, was a save now; answered if so.
pub fn answer_save(frame: &[u8], sender: u32) -> bool {
    let shell =
        nonos_app_skeleton::discover::lookup_service(SHELL).is_some_and(|r| r.pid == sender);
    match saved(frame, shell, |_| crate::linux::keep::save_now()) {
        Some(reply) => {
            let _ = ipc_reply(sender, &reply);
            true
        }
        None => false,
    }
}

/// The answer to `frame` when it is a save now, the save run only for the
/// shell; None for any other frame.
pub fn saved(
    frame: &[u8],
    from_shell: bool,
    save: impl FnOnce(u8) -> u8,
) -> Option<[u8; SAVE_LEN]> {
    is_save(frame).then(|| answer(frame, from_shell, save))
}
