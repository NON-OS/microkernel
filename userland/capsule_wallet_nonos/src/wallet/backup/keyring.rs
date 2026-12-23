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

//! The backup's keyring calls: start the file, poll for it on the tick,
//! start the check of what was read back. Each call answers at once.

use nonos_backup::job::Done;
use nonos_backup::password::refused;
use nonos_backup::wire::{
    check_request, read_answer, seal_request, Check, Seal, OP_CHECK, OP_POLL, OP_SEAL,
};

use super::flow::{answered, Step, SILENT};
use crate::wallet::ipc::{keyring_call, HDR_LEN};
use crate::wallet::state::State;
use crate::wallet::vault::backup_disk::Vfs;

const BUSY: &str = "Another backup is being made. Wait for it, then save again.";
const NO_WORDS: &str = "This wallet came from a private key: it has no recovery words to back up.";
const NO_KEYRING: &str = "The keyring did not take the backup. Nothing was saved.";

/// The first four bytes of the wallet's first account.
fn fingerprint(state: &State) -> [u8; 4] {
    let a = state.acct.list.first().map_or(state.acct.address, |a| a.address);
    [a[0], a[1], a[2], a[3]]
}

fn said(rc: i32) -> &'static str {
    match rc {
        -16 => BUSY,
        -2 => NO_WORDS,
        _ => NO_KEYRING,
    }
}

/// The form's Save: the passwords checked, then the keyring asked.
pub fn save(state: &mut State) {
    let f = &mut state.backup;
    if f.busy() {
        return;
    }
    if let Some(why) = refused(&f.password, &f.again) {
        f.said = Some(why);
        return;
    }
    let (port, pid, wallet) =
        (state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    let s = Seal {
        pid,
        wallet,
        fingerprint: fingerprint(state),
        password: state.backup.password.as_bytes(),
    };
    let mut req = seal_request(&s);
    let rc = keyring_call(port, OP_SEAL, &req, 0);
    crate::wallet::ipc::wipe(&mut req);
    let f = &mut state.backup;
    match rc {
        Ok(_) => {
            (f.step, f.said) = (Step::Making, None);
            f.since_ms = nonos_libc::mk_uptime_ms();
        }
        Err(rc) => f.said = Some(said(rc)),
    }
}

/// On the tick while the keyring works: ask once; true when it moved on.
pub fn tick(state: &mut State) -> bool {
    if !state.backup.busy() {
        return false;
    }
    /* A keyring that stopped answering, or answers EAGAIN for ever, ends
     * the save instead of the seconds counting on without end. */
    if state.backup.overdue(nonos_libc::mk_uptime_ms()) {
        state.backup.step = Step::Stopped(SILENT);
        state.backup.wipe();
        return true;
    }
    let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
    let done =
        match keyring_call(port, OP_POLL, &pid.to_le_bytes(), nonos_backup::wire::MAX_FILE + 1) {
            Ok(rx) => read_answer(rx.get(HDR_LEN..).unwrap_or(&[])).unwrap_or(Done::Failed),
            Err(-11) => return false,
            Err(_) => Done::Failed,
        };
    let Some(back) = answered(&mut state.backup, done, &mut Vfs) else { return true };
    state.backup.since_ms = nonos_libc::mk_uptime_ms();
    let wallet = state.vault.wallet_id;
    let c = Check { pid, wallet, password: state.backup.password.as_bytes(), file: &back };
    let mut req = check_request(&c);
    let rc = keyring_call(port, OP_CHECK, &req, 0);
    crate::wallet::ipc::wipe(&mut req);
    if let Err(rc) = rc {
        state.backup.step = Step::Stopped(said(rc));
        state.backup.wipe();
    }
    true
}
