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
//! The restore's calls: the files listed and read, the keyring asked to
//! open one and polled for it, and the wallet it holds taken up or put
//! away. The words never come here.

use nonos_app_skeleton::EventOutcome;
use nonos_backup::job::{Done, Offer};
use nonos_backup::wire::{
    open_request, read_answer, take_request, MAX_FILE, OP_OPEN, OP_POLL, OP_TAKE,
};

use super::flow::late;
use super::restore::{standing, At, Standing, NOT_OPENED};
use crate::wallet::event::locking::keep::{keep, keep_beside};
use crate::wallet::event::locking::keep_plan::Came;
use crate::wallet::ipc::{forget_key, keyring_call, wallet_address, ESTALE, HDR_LEN};
use crate::wallet::state::{State, VIEW_HOME, VIEW_RESTORE};
use crate::wallet::vault::{backup_disk, backup_files};

const BUSY: &str = "The keyring is still busy with another backup. Try again in a few seconds.";
const NO_FILES: &str = "The files on this computer could not be read just now. Try again.";
const NOT_STORED: &str = "The keyring could not store this wallet. Nothing was changed: try again.";
const GONE: &str = "The keyring no longer holds what the file opened to. Open it again.";
const NO_ADDRESS: &str = "The keyring opened this wallet but did not name it, so it was put away. \
    Nothing was changed: type the password again.";
pub const RESTARTED: &str = "The keyring restarted before this wallet was stored. Nothing was \
    changed: type the password again.";
pub const SILENT: &str = "The keyring did not open the file in two minutes. Nothing was changed: \
    try again.";

/// Open the screen: the backup files that are here.
pub fn open(state: &mut State) -> EventOutcome {
    state.failure = None;
    state.view = VIEW_RESTORE;
    state.scroll = 0;
    if !state.restore.busy() {
        close(state);
    }
    list(state);
    EventOutcome::Repaint
}

pub fn list(state: &mut State) {
    match backup_files::list() {
        Some(files) => state.restore.files = files,
        None => state.restore.said = Some(NO_FILES),
    }
}

pub fn pick(state: &mut State, i: usize) {
    let Some(path) = state.restore.files.get(i) else { return };
    let read = backup_disk::read_picked(path.as_bytes());
    state.restore.picked(i, read);
}

/// Put it all away; the keyring wipes the words it holds for it.
pub fn close(state: &mut State) {
    if state.restore.close() {
        put_away(state);
    }
}

fn put_away(state: &State) {
    let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
    let _ = keyring_call(port, OP_TAKE, &take_request(pid, None), 0);
}

/// Ask the keyring to open the file under the password typed.
pub fn ask(state: &mut State) {
    let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
    let r = &mut state.restore;
    if r.at != At::Password {
        return;
    }
    if r.password.is_empty() {
        r.said = Some("Type the password the file was saved under.");
        return;
    }
    let mut req = open_request(pid, r.password.as_bytes(), &r.file);
    let rc = keyring_call(port, OP_OPEN, &req, 0);
    crate::wallet::ipc::wipe(&mut req);
    match rc {
        Ok(_) => {
            (r.at, r.said) = (At::Opening, None);
            r.since_ms = nonos_libc::mk_uptime_ms();
        }
        Err(-16) => r.said = Some(BUSY),
        Err(_) => r.said = Some(NOT_OPENED),
    }
}

/// On the tick while the keyring works: ask once; true when it moved on.
pub fn tick(state: &mut State) -> bool {
    /* A screen left another way keeps nothing. */
    if state.view != VIEW_RESTORE && state.restore.at != At::Pick && !state.restore.busy() {
        close(state);
    }
    if !state.restore.busy() {
        return false;
    }
    /* Waited for no longer than for a backup that is made. */
    if late(state.restore.since_ms, nonos_libc::mk_uptime_ms()) {
        if state.restore.at == At::Dropped {
            put_away(state);
        }
        state.restore.failed(SILENT);
        return true;
    }
    let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
    let done = match keyring_call(port, OP_POLL, &pid.to_le_bytes(), MAX_FILE + 1) {
        Ok(rx) => read_answer(rx.get(HDR_LEN..).unwrap_or(&[])).unwrap_or(Done::Failed),
        Err(-11) => return false,
        Err(_) => Done::Failed,
    };
    if state.restore.answered(done) {
        put_away(state);
    }
    true
}

/// What restoring `o` would do here, now.
pub fn stands(state: &State, o: &Offer) -> Standing {
    let mut open: alloc::vec::Vec<[u8; 20]> = state.acct.list.iter().map(|a| a.address).collect();
    if state.acct.address_ready {
        open.push(state.acct.address);
    }
    let v = &state.vault;
    let waited = crate::wallet::event::vault_gave_up(v.silent_since, nonos_libc::mk_uptime_ms());
    standing(&o.address, &open, (v.restore_tried, waited, v.present))
}

/// The person said yes: the keyring stores the wallet and it is taken up.
pub fn take(state: &mut State) {
    let At::Confirm(o) = state.restore.at else { return };
    let to = stands(state, &o);
    if !matches!(to, Standing::Free | Standing::Beside) {
        return;
    }
    let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
    let now = nonos_libc::mk_time_millis().max(0) as u64;
    let req = take_request(pid, Some((now, now.saturating_add(31_536_000_000))));
    let id = match keyring_call(port, OP_TAKE, &req, 4) {
        Ok(rx) => match rx.get(HDR_LEN..HDR_LEN + 4) {
            Some(b) => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            None => return state.restore.said = Some(NOT_STORED),
        },
        Err(-2) => return state.restore.failed(GONE),
        Err(_) => return state.restore.said = Some(NOT_STORED),
    };
    /* The keyring names it itself: it must be the one just shown. */
    match wallet_address(port, pid, id) {
        Ok(named) if named == o.address => {}
        /* Nothing was written yet: the file and its password open it again. */
        Err(ESTALE) => return state.restore.failed(RESTARTED),
        _ => {
            let _ = forget_key(port, pid, id);
            return state.restore.failed(NO_ADDRESS);
        }
    }
    state.vault.wallet_id = id;
    state.vault.lonewolf = Some(o.tagged);
    (state.acct.address, state.acct.address_ready) = (o.address, true);
    state.status = b"wallet restored from its backup file";
    if to == Standing::Free {
        keep(state, Came::Words);
    } else {
        keep_beside(state);
    }
    close(state);
    state.view = VIEW_HOME;
    crate::wallet::accounts::begin_scan(state);
    let _ = crate::wallet::event::probe::probe_tick::probe_kick(state);
}
