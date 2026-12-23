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

//! Looking for further accounts of the phrase. The keyring answers the
//! addresses of the next few, one read says which were ever used, and only
//! those are derived and kept, as they come. The person can stop it and go
//! on; a read that does not come is asked again, then said.

use alloc::vec::Vec;

use super::account::derive;
use super::file::MAX_ACCOUNTS;
use super::scan::{Look, Walk};
use crate::wallet::ipc::wallet_addresses;
use crate::wallet::net::step::Job;
use crate::wallet::send::sender::is_settle_path;
use crate::wallet::state::{State, WORDS_UNREAD};

/// Between two reads, so that a public node is not flooded.
const PAUSE_MS: i64 = 1_000;
/// Before a read that did not come is asked again, and how often it is.
const RETRY_MS: i64 = 4_000;
const TRIES: u8 = 3;
/// The keyring has no room for another key.
const FULL: i32 = -28;

const UNKEPT: &str = "Accounts were found, but the store would not keep the list, so they are \
    gone from it at reboot. Look for them again then.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    /// By the person.
    Stopped,
    /// The network did not answer, or the keyring did not.
    Unread,
    KeyringSilent,
    Done,
}

/// A used account the list has no room for.
pub type Beyond = (u8, bool, [u8; 20]);

/// The look: how far it came, on which network, and what it found.
#[derive(Clone, Debug)]
pub struct Scan {
    pub walk: Walk,
    pub phase: Phase,
    pub chain: u64,
    /// The addresses asked about now.
    pub asked: Option<(Look, Vec<[u8; 20]>)>,
    pub found: u8,
    pub beyond: Vec<Beyond>,
    /// The settle account, when it was used: named, never listed.
    pub settle: Option<[u8; 20]>,
    pub tries: u8,
    pub next_ms: i64,
}

impl Scan {
    pub fn new(chain: u64) -> Self {
        Self {
            walk: Walk::default(),
            phase: Phase::Running,
            chain,
            asked: None,
            found: 0,
            beyond: Vec::new(),
            settle: None,
            tries: 0,
            next_ms: 0,
        }
    }

    /// Go on from where it stands, for GAP more when it had ended.
    fn go_on(&mut self) {
        if self.phase == Phase::Done {
            self.walk.further();
        }
        (self.phase, self.tries, self.next_ms) = (Phase::Running, 0, 0);
    }
}

/// Look for further accounts of the phrase just restored, account 0 first.
pub fn begin(state: &mut State) {
    super::reset_root(state);
    look(state);
}

/// Look from the first further account on.
pub fn look(state: &mut State) {
    state.acct.scan = Some(Scan::new(crate::wallet::chain::current().id));
}

/// The person's press: stop it, go on, look further, or begin.
pub fn press(state: &mut State) {
    let end = state.acct.scan.as_ref().is_none_or(|s| {
        s.chain != crate::wallet::chain::current().id
            || (s.phase == Phase::Done && s.walk.at_the_end())
    });
    match &mut state.acct.scan {
        Some(s) if !end && s.phase == Phase::Running => s.phase = Phase::Stopped,
        Some(s) if !end => s.go_on(),
        _ => look(state),
    }
}

/// The next read, or None when none is due.
pub fn job(state: &mut State, now: i64) -> Option<Job> {
    if state.locked {
        return None;
    }
    let chain = crate::wallet::chain::current();
    let scan = state.acct.scan.as_mut().filter(|s| s.phase == Phase::Running)?;
    if scan.chain != chain.id {
        /* What was used is another question on another network. */
        *scan = Scan::new(chain.id);
    }
    if now < scan.next_ms {
        return None;
    }
    let Some(look) = scan.walk.next() else {
        scan.phase = Phase::Done;
        return None;
    };
    if scan.asked.as_ref().is_none_or(|a| a.0 != look) {
        scan.asked = None;
        /* Words not read back at boot are asked for again, as before a derive. */
        if state.acct.words == WORDS_UNREAD {
            super::words(state);
        }
        let (port, owner) = (state.vault.keyring_port, state.vault.owner_pid);
        let all = wallet_addresses(port, owner, super::root_id(state), &look);
        let scan = state.acct.scan.as_mut()?;
        match all {
            Ok(all) => scan.asked = Some((look, all)),
            Err(_) => {
                scan.phase = Phase::KeyringSilent;
                return None;
            }
        }
    }
    let all = state.acct.scan.as_ref()?.asked.as_ref()?.1.clone();
    Some(Job::used(all, chain))
}

/// A read ended: whether each of `all` was used on `chain`, or None when it
/// did not come whole. One the look no longer waits for is dropped.
pub fn took(state: &mut State, chain: u64, all: &[[u8; 20]], used: Option<&[bool]>, now: i64) {
    let Some(scan) = &mut state.acct.scan else { return };
    let Some((look, _)) = scan.asked.as_ref().filter(|a| a.1 == all).cloned() else { return };
    if scan.chain != chain || state.locked {
        return;
    }
    let Some(used) = used.filter(|u| u.len() == all.len()) else {
        scan.tries += 1;
        scan.next_ms = now.saturating_add(RETRY_MS);
        if scan.tries >= TRIES && scan.phase == Phase::Running {
            scan.phase = Phase::Unread;
        }
        return;
    };
    /* An account already in the list stands, so its path goes on past it. */
    let held =
        |state: &State, p: (u8, bool)| state.acct.list.iter().any(|a| (a.index, a.branched) == p);
    let before = state.acct.list.len();
    let mut stands = Vec::with_capacity(used.len());
    for ((path, address), used) in look.paths().zip(all).zip(used) {
        let had = held(state, path);
        /* The settle account counts as used, so the look goes on past it, but
         * it is not listed: the Ethereum side does not show it. */
        if *used && !had && is_settle_path(path.0, path.1) {
            state.acct.scan.iter_mut().for_each(|s| s.settle = Some(*address));
        } else if *used && !had && !kept(state, path, address) {
            /* What came before it is kept all the same. */
            keep(state, before);
            return;
        }
        stands.push(*used || had);
    }
    keep(state, before);
    let Some(scan) = &mut state.acct.scan else { return };
    scan.walk.took(&look, stands.into_iter());
    (scan.asked, scan.tries, scan.next_ms) = (None, 0, now.saturating_add(PAUSE_MS));
    if scan.walk.next().is_none() {
        scan.phase = Phase::Done;
    }
}

/// Keep the list when it grew past `before`, or say that it goes at reboot.
fn keep(state: &mut State, before: usize) {
    if state.acct.list.len() > before && !super::save(state) {
        state.failure = Some(UNKEPT);
    }
}

/// Put the used account at `path` in the list, or name it when there is no
/// room. False when the keyring did not derive it: it is asked for again.
fn kept(state: &mut State, (index, branched): (u8, bool), address: &[u8; 20]) -> bool {
    let room = state.acct.list.len() < usize::from(MAX_ACCOUNTS);
    let account = match room {
        true => derive(state, index, branched),
        false => Err(FULL),
    };
    let Some(scan) = &mut state.acct.scan else { return false };
    match account {
        Ok(account) if account.address == *address => {
            state.acct.list.push(account);
            scan.found = scan.found.saturating_add(1);
            true
        }
        Err(FULL) => {
            let one = (index, branched, *address);
            if !scan.beyond.contains(&one) {
                scan.beyond.push(one);
            }
            true
        }
        _ => {
            scan.phase = Phase::KeyringSilent;
            false
        }
    }
}
