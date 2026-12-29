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

//! The five lock operations (`nonos_lock::wire`). Only the shell checks,
//! loads, reads the standing and says the screen locked; the shell and
//! first-boot setup set. The pid in each body must be the sender's. The
//! blob to keep is made once for each change of the record or of the
//! homes' sealed master, and handed back with every answer that changed it.
//! A right check opens the homes' master (home/); a lock wipes it.

use alloc::vec::Vec;

use nonos_libc::mk_uptime_ms;
use nonos_lock::verify::PassKey;
use nonos_lock::wire::{
    parse_check, parse_load, parse_set, parse_state, standing, E_ACCES, E_BUSY, E_EXIST, E_INVAL,
    E_NOENT, E_NOMEM, E_WAIT, E_WRONG, OK, OP_LOCK_CHECK, OP_LOCK_GIVE_UP, OP_LOCK_KEPT,
    OP_LOCK_LOAD, OP_LOCK_SET, OP_LOCK_SHUT, OP_LOCK_STATE,
};
use nonos_lock::SALT_LEN;

use super::blob::{self, ReadError};
use super::keeper::{Keeper, Outcome};
use crate::home::Homes;
use crate::protocol::{encode_response, Request};
use crate::vault::Sealed;

/// The verifier, the homes' master, and the blob made for them last.
#[derive(Default)]
pub struct Lock {
    pub keeper: Keeper,
    pub homes: Homes,
    pub blob: Vec<u8>,
}

impl Lock {
    fn remake(&mut self) {
        let homes = self.homes.sealed();
        self.blob = self.keeper.record().map(|r| blob::make(r, homes)).unwrap_or_default();
    }

    /// A right check with `key`: the homes' master opened, or one made where
    /// the machine gives a root (a machine with no TPM keeps no homes).
    fn open_homes(&mut self, key: &PassKey) {
        let Ok(mut root) = crate::vault::root::machine_root() else { return };
        let _ = self.homes.unlock(&root, &key.0, &mut fresh);
        nonos_lock::wipe::secure_zero(&mut root);
    }
}

/// 44 fresh bytes: a key, then a nonce.
pub(crate) fn fresh() -> Option<[u8; 44]> {
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    let ok = crate::entropy::gather_secret(&mut a) && crate::entropy::gather_secret(&mut b);
    let mut out = [0u8; 44];
    out[..32].copy_from_slice(&a);
    out[32..].copy_from_slice(&b[..12]);
    nonos_lock::wipe::secure_zero(&mut a);
    nonos_lock::wipe::secure_zero(&mut b);
    if ok {
        Some(out)
    } else {
        nonos_lock::wipe::secure_zero(&mut out);
        None
    }
}

pub fn handle(lock: &mut Lock, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let now = mk_uptime_ms();
    // Every lock op comes from the shell or setup, admitted by the caller's
    // endpoint (lock_callers.rs): hearing one is hearing the shell.
    lock.homes.heard(now);
    let (status, body) = match req.op {
        OP_LOCK_SET => set(lock, req.payload, sender_pid, now, false),
        OP_LOCK_GIVE_UP => set(lock, req.payload, sender_pid, now, true),
        OP_LOCK_KEPT => kept(lock, req.payload, sender_pid),
        OP_LOCK_CHECK => check(lock, req.payload, sender_pid, now),
        OP_LOCK_LOAD => load(lock, req.payload, sender_pid, now),
        OP_LOCK_STATE => state(lock, req.payload, sender_pid, now),
        OP_LOCK_SHUT => shut(lock, req.payload, sender_pid),
        _ => (E_INVAL, Vec::new()),
    };
    encode_response(req.seq, status, &body)
}

fn own(payload_pid: u32, sender_pid: u32) -> bool {
    crate::server::resolve_caller(payload_pid, sender_pid).is_some()
}

/// A change of passphrase; `give_up` when the person agreed to give up kept
/// homes whose master does not open, and only then.
fn set(lock: &mut Lock, payload: &[u8], sender: u32, now: i64, give_up: bool) -> (i32, Vec<u8>) {
    let Some((pid, current, new)) = parse_set(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    if !crate::home::rule::may_give_up(give_up, lock.homes.stuck()) {
        return (E_INVAL, Vec::new());
    }
    let mut draw = [0u8; 32];
    if !crate::entropy::gather_secret(&mut draw) {
        return (E_NOMEM, Vec::new());
    }
    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&draw[..SALT_LEN]);
    nonos_lock::wipe::secure_zero(&mut draw);
    let Lock { keeper, homes, .. } = lock;
    let mut keep = |prior: Option<&PassKey>, new: &PassKey| -> bool {
        if give_up {
            homes.forget();
        }
        reseal(homes, prior, new)
    };
    let outcome = keeper.set(current, new, &salt, now, &mut keep);
    nonos_lock::wipe::secure_zero(&mut salt);
    answer(lock, outcome, now)
}

/// The homes' master sealed again under `new`: opened first under `prior`
/// when it is not open, or drawn when there is none. False keeps the old
/// record: a master that is sealed and does not open is never let go of.
fn reseal(homes: &mut Homes, prior: Option<&PassKey>, new: &PassKey) -> bool {
    let root = match crate::vault::root::machine_root() {
        Ok(root) => root,
        // No TPM: no homes are kept, and nothing is sealed under the passphrase.
        Err(nonos_libc::MACHINE_KEY_NO_TPM) => return homes.sealed().is_none(),
        Err(_) => return false,
    };
    let mut root = root;
    if homes.sealed().is_none() {
        // None kept yet: one is drawn sealed under the new passphrase, or,
        // when none can be drawn now, the next right check makes it.
        let _ = homes.unlock(&root, &new.0, &mut fresh);
        nonos_lock::wipe::secure_zero(&mut root);
        return true;
    }
    if homes.master().is_none() {
        if let Some(p) = prior {
            let _ = homes.unlock(&root, &p.0, &mut fresh);
        }
    }
    let ok = match fresh() {
        Some(mut f) => {
            let mut nonce = [0u8; 12];
            nonce.copy_from_slice(&f[32..]);
            nonos_lock::wipe::secure_zero(&mut f);
            let ok = homes.master().is_some() && homes.rekey(&root, &new.0, &nonce);
            nonos_lock::wipe::secure_zero(&mut nonce);
            ok
        }
        None => false,
    };
    nonos_lock::wipe::secure_zero(&mut root);
    ok
}

fn check(lock: &mut Lock, payload: &[u8], sender: u32, now: i64) -> (i32, Vec<u8>) {
    let Some((pid, passphrase)) = parse_check(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    let (outcome, key) = lock.keeper.check_keyed(passphrase, now);
    if let Some(key) = key.as_ref() {
        lock.open_homes(key);
    }
    answer(lock, outcome, now)
}

/// The screen locked: every key held for it goes.
/// The shell wrote `bytes` and persisted it: when it is the blob held, the
/// master it carries is on the disk.
fn kept(lock: &mut Lock, payload: &[u8], sender: u32) -> (i32, Vec<u8>) {
    let Some((pid, bytes)) = parse_load(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    if !crate::home::rule::kept_is_held(&lock.blob, bytes) {
        return (E_NOENT, Vec::new());
    }
    lock.homes.written();
    (OK, Vec::new())
}

fn shut(lock: &mut Lock, payload: &[u8], sender: u32) -> (i32, Vec<u8>) {
    let Some(pid) = parse_state(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    lock.homes.shut();
    (OK, Vec::new())
}

fn load(lock: &mut Lock, payload: &[u8], sender: u32, now: i64) -> (i32, Vec<u8>) {
    let Some((pid, bytes)) = parse_load(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    if lock.keeper.held() {
        return (E_EXIST, Vec::new());
    }
    match blob::read(bytes) {
        Ok((record, sealed, homes)) => {
            let _ = lock.keeper.load(record, now);
            lock.homes.taken(homes);
            /*
             * A blob sealed under the legacy root (ledger H-21) is made again
             * under this capsule's bound root. The shell reads the blob back
             * with OP_LOCK_STATE, which it asks right after a load and every
             * few seconds, and writes it over the old one when it differs.
             */
            match sealed {
                Sealed::Bound => lock.blob = bytes.to_vec(),
                Sealed::Legacy => {
                    lock.remake();
                    // Not made now (no entropy): keep the blob that opened,
                    // never an empty one the shell would write over it.
                    if lock.blob.is_empty() {
                        lock.blob = bytes.to_vec();
                    }
                }
            }
            (OK, Vec::new())
        }
        Err(ReadError::NoKey) => (E_NOENT, Vec::new()),
        Err(ReadError::NotNow) => (E_BUSY, Vec::new()),
        Err(ReadError::Malformed) => (E_INVAL, Vec::new()),
    }
}

fn state(lock: &mut Lock, payload: &[u8], sender: u32, now: i64) -> (i32, Vec<u8>) {
    let Some(pid) = parse_state(payload) else {
        return (E_INVAL, Vec::new());
    };
    if !own(pid, sender) {
        return (E_ACCES, Vec::new());
    }
    (OK, standing(lock.keeper.held(), lock.keeper.count(now), &lock.blob))
}

/// The status and body for an outcome; a changed record is sealed again.
fn answer(lock: &mut Lock, outcome: Outcome, now: i64) -> (i32, Vec<u8>) {
    let count = |l: &Lock| -> Vec<u8> { l.keeper.count(now).encode().to_vec() };
    match outcome {
        Outcome::Taken => {
            lock.remake();
            (OK, lock.blob.clone())
        }
        Outcome::Wrong => {
            lock.remake();
            let mut body = count(lock);
            body.extend_from_slice(&lock.blob);
            (E_WRONG, body)
        }
        Outcome::Wait => (E_WAIT, count(lock)),
        Outcome::NoRecord => (E_NOENT, Vec::new()),
        Outcome::Held => (E_EXIST, Vec::new()),
        Outcome::Invalid => (E_INVAL, Vec::new()),
        Outcome::NoMemory => (E_NOMEM, Vec::new()),
        // The old passphrase and its blob stand; nothing changed. When the
        // kept homes do not open, the person is asked to give them up.
        Outcome::NotKept => (crate::home::rule::not_kept(lock.homes.stuck()), Vec::new()),
    }
}
