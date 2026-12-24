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
//! The scan for further accounts after a restore from words (scan.rs): the
//! keyring derives the next address, one snapshot read says whether it was
//! ever used, and it is kept in the list or taken back out of the keyring.
//! A read that does not come stops the scan and says what was not looked at.

use super::account::derive;
use super::file::MAX_ACCOUNTS;
use alloc::vec::Vec;

use super::scan::{plan, used, Probe};
use crate::wallet::ipc::forget_key;
use crate::wallet::net::read_snapshot::Snapshot;
use crate::wallet::net::step::Job;
use crate::wallet::state::State;

const UNCHECKED: &[u8] =
    b"not every further account could be looked for; restore from the words again when online";

/// The scan under way: what was looked at, and the address being read.
#[derive(Clone, Default)]
pub struct Scan {
    pub seen: Vec<Probe>,
    pub at: Option<super::Account>,
}

/// Look for further accounts of the phrase just restored, account 0 first.
pub fn begin(state: &mut State) {
    super::reset_root(state);
    state.acct.scan = Some(Scan::default());
}

pub fn scanning(state: &State) -> bool {
    state.acct.scan.is_some()
}

/// Take back the address being looked at, before another account is derived:
/// its read is dropped, and it is looked at again unless it was just added.
pub(super) fn step_back(state: &mut State) {
    if let Some(at) = state.acct.scan.as_mut().and_then(|s| s.at.take()) {
        let _ = forget_key(state.vault.keyring_port, state.vault.owner_pid, at.id);
    }
}

/// The read the scan needs next, deriving its address first; None when no
/// scan runs or it just ended.
pub fn job(state: &mut State) -> Option<Job> {
    let held: Vec<(u8, bool)> = state.acct.list.iter().map(|a| (a.index, a.branched)).collect();
    let scan = state.acct.scan.as_mut()?;
    if let Some(at) = &scan.at {
        return Some(Job::snapshot(&at.address));
    }
    let room = usize::from(MAX_ACCOUNTS).saturating_sub(held.len());
    let Some((index, branched)) = plan(&mut scan.seen, &held, room) else {
        state.acct.scan = None;
        let _ = super::save(state);
        return None;
    };
    match derive(state, index, branched) {
        Ok(account) => {
            let address = account.address;
            state.acct.scan.as_mut()?.at = Some(account);
            Some(Job::snapshot(&address))
        }
        Err(_) => {
            state.acct.scan = None;
            state.status = UNCHECKED;
            None
        }
    }
}

/// A finished snapshot of the address being looked at: true when it was
/// the scan's, whatever it said.
pub fn took(state: &mut State, address: &[u8; 20], snap: Option<&Snapshot>) -> bool {
    let Some(at) = state.acct.scan.as_ref().and_then(|s| s.at) else { return false };
    if at.address != *address {
        return false;
    }
    let was = snap.and_then(|s| used(s.nonce, &[s.eth_balance, s.nox_balance, s.usdc_balance]));
    let (port, owner) = (state.vault.keyring_port, state.vault.owner_pid);
    /* The settle account is looked at like any path, so the scan goes on
     * past it, but it is never listed: the Ethereum side does not show it. */
    let listed = !crate::wallet::send::sender::is_settle_path(at.index, at.branched);
    match was {
        /* Kept at once, so a scan cut short loses none it found. */
        Some(true) if listed => {
            state.acct.list.push(at);
            let _ = super::save(state);
        }
        _ => {
            let _ = forget_key(port, owner, at.id);
        }
    }
    let Some(scan) = state.acct.scan.as_mut() else { return true };
    scan.at = None;
    match was {
        Some(used) => scan.seen.push(Probe { index: at.index, branched: at.branched, used }),
        None => {
            state.acct.scan = None;
            state.status = UNCHECKED;
            let _ = super::save(state);
        }
    }
    true
}
