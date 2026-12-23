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
//! Restoring a wallet from its backup file. The worker opens the file; its
//! words stay here (store/offered.rs) and the wallet is told their first
//! address and the day they were saved. Only when the person says yes to
//! that wallet are the words stored, as words typed in are.

use alloc::vec::Vec;

use nonos_backup::job::{Done, Job, Offer};
use nonos_backup::phrase::Phrase;
use nonos_backup::wire::{parse_open, parse_take};
use nonos_hd::bip39::lonewolf_tagged;

use super::{slot, started};
use crate::protocol::{encode_response, Request, EACCES, EINVAL, ENOSPC};
use crate::server::caller::resolve_caller;
use crate::server::{ethaddr::address_of, hd, take_backup};
use crate::store::{eth_secret_valid, KeyType, Store, StoreError};

/// Start opening the file sent under the password sent.
pub fn open(req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some((pid, password, file)) = parse_open(req.payload) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let Some(pid) = resolve_caller(pid, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let job = Job::Open { file: file.to_vec(), password: password.to_vec() };
    started(req.seq, slot::start(job, pid))
}

fn key_of(phrase: &Phrase) -> Option<[u8; 32]> {
    hd::account_key_from_words(phrase.words()).filter(eth_secret_valid)
}

/// Hold the words a file opened to, and say whose they are.
pub(super) fn offer(store: &mut Store, pid: u32, phrase: Phrase, day: u32) -> Done {
    let Some(mut key) = key_of(&phrase) else { return Done::Failed };
    let address = address_of(&key);
    crate::wipe::wipe(&mut key[..]);
    let Some(address) = address else { return Done::Failed };
    let tagged = lonewolf_tagged(phrase.words());
    store.offer(pid, phrase);
    Done::Offer(Offer { address, day, tagged })
}

/// Store the wallet offered to the caller, or put it away.
pub fn take(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some((pid, life)) = parse_take(req.payload) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let Some(pid) = resolve_caller(pid, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let Some((now, until)) = life else {
        store.withdraw(pid);
        return encode_response(req.seq, 0, &[]);
    };
    let kept = take_backup::take(store, pid, key_of, |store, key, phrase| {
        match store.store(KeyType::Secp256k1Eth, key, pid, now, until) {
            Ok(id) if hd::keep_seed(store, id, phrase.words(), pid, now, until) => Ok(id),
            Ok(_) | Err(StoreError::Full) => Err(ENOSPC),
            Err(_) => Err(EINVAL),
        }
    });
    match kept {
        Ok(id) => encode_response(req.seq, 0, &id.to_le_bytes()),
        Err(e) => encode_response(req.seq, e, &[]),
    }
}
