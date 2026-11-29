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

//! Who may reach git credentials. The shell enrols, loads, removes and
//! lists them and keeps their sealed blobs; only the terminal asks for a
//! token, and only through RELEASE, which also needs KEYRING and the
//! person's grant (gitcred/handlers.rs). Nobody else reaches any of them.

use nonos_gitcred::wire::{
    OP_CRED_ENROL, OP_CRED_INDEX, OP_CRED_LIST, OP_CRED_LOAD, OP_CRED_RELEASE, OP_CRED_REMOVE,
};

const SHELL: &[u8] = b"desktop_shell";
const TERMINALS: [&[u8]; 4] =
    [b"app.terminal", b"app.terminal.1", b"app.terminal.2", b"app.terminal.3"];

pub fn gitcred_callers(op: u16) -> Option<&'static [&'static [u8]]> {
    match op {
        OP_CRED_INDEX | OP_CRED_ENROL | OP_CRED_LOAD | OP_CRED_REMOVE | OP_CRED_LIST => {
            Some(&[SHELL])
        }
        OP_CRED_RELEASE => Some(&TERMINALS),
        _ => None,
    }
}

/// Whether `sender_pid` may ask credential op `op`; false for any other op
/// and for pid 0.
pub fn gitcred_may_ask(op: u16, sender_pid: u32, owner_of: impl Fn(&[u8]) -> Option<u32>) -> bool {
    match gitcred_callers(op) {
        None => false,
        Some(names) => sender_pid != 0 && names.iter().any(|n| owner_of(n) == Some(sender_pid)),
    }
}
