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
//! "Check it now", right after a save: the password typed again from
//! memory or paper, the file read back from the disk as it lies there, and
//! the keyring asked to open it and compare.

use nonos_backup::disk::{Disk, PATH};
use nonos_backup::wire::{check_request, Check, OP_CHECK};

use super::flow::{Flow, Step, NOT_READ};
use crate::wallet::ipc::keyring_call;
use crate::wallet::state::State;
use crate::wallet::vault::backup_disk::Vfs;

pub fn begin(f: &mut Flow) {
    f.wipe();
    f.step = Step::Retype;
}

pub fn ask(state: &mut State) {
    if state.backup.password.is_empty() {
        state.backup.said = Some("Type the password you saved it under.");
        return;
    }
    let Some(file) = Vfs.read(PATH) else {
        state.backup.said = Some(NOT_READ);
        return;
    };
    let (pid, wallet) = (state.vault.owner_pid, state.vault.wallet_id);
    let c = Check { pid, wallet, password: state.backup.password.as_bytes(), file: &file };
    let mut req = check_request(&c);
    let rc = keyring_call(state.vault.keyring_port, OP_CHECK, &req, 0);
    crate::wallet::ipc::wipe(&mut req);
    let f = &mut state.backup;
    match rc {
        Ok(_) => {
            (f.step, f.said) = (Step::Reopening, None);
            f.since_ms = nonos_libc::mk_uptime_ms();
        }
        Err(rc) => f.said = Some(super::keyring::said(rc)),
    }
}
