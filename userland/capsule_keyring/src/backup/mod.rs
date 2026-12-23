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

//! The wallet's encrypted backup (nonos_backup): the keyring makes the file
//! of the recovery words it holds under the password the wallet passes, or
//! opens a file once and says whether it holds those words, or opens one to
//! restore it (restore.rs). The Argon2 runs
//! on a worker thread (slot.rs), so the keyring answers everything else,
//! the lock screen included, while it runs, and the wallet polls for it.
//! The words never leave here except inside the file.

mod restore;
mod slot;

pub use restore::{open, take};

use alloc::vec::Vec;

use nonos_backup::job::{text, Done, Job};
use nonos_backup::wire::{answer, parse_check, parse_seal};

use crate::protocol::{encode_response, Request, EACCES, EBUSY, EINVAL, ENODEV, ENOENT};
use crate::server::caller::resolve_caller;
use crate::store::{Store, StoreError};

/// Still running: ask again.
const EAGAIN: i32 = -11;

/// The keyring's heap with room for the backup's Argon2 beside the lock
/// screen's: 64 MiB more, mapped only while a backup runs.
pub const HEAP_WITH_BACKUP: usize =
    crate::lock::HEAP_WITH_LOCK + nonos_lock::argon2::MAX_M_KIB as usize * 1024;

fn words_of(store: &mut Store, wallet: u32, pid: u32) -> Result<Vec<u8>, i32> {
    match store.shield_words(wallet, pid) {
        Ok(w) => text(&w.indices[..usize::from(w.count)]).ok_or(EINVAL),
        Err(StoreError::AccessDenied) => Err(EACCES),
        Err(StoreError::NotFound) => Err(ENOENT),
        Err(_) => Err(EINVAL),
    }
}

/// Days since 1970 by this machine's clock, 0 while it is not set.
fn today() -> u32 {
    u32::try_from(nonos_libc::mk_time_millis().max(0) / 86_400_000).unwrap_or(0)
}

fn started(seq: u32, r: Result<(), i32>) -> Vec<u8> {
    encode_response(seq, r.err().unwrap_or(0), &[])
}

/// Start a file of wallet `wallet`'s words under the password sent.
pub fn seal(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some(s) = parse_seal(req.payload) else { return encode_response(req.seq, EINVAL, &[]) };
    let Some(pid) = resolve_caller(s.pid, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let words = match words_of(store, s.wallet, pid) {
        Ok(w) => w,
        Err(e) => return encode_response(req.seq, e, &[]),
    };
    let mut salt = [0u8; 32];
    if !crate::entropy::gather_secret(&mut salt) {
        return encode_response(req.seq, ENODEV, &[]);
    }
    let job = Job::Seal {
        words,
        password: s.password.to_vec(),
        salt,
        fingerprint: s.fingerprint,
        day: today(),
    };
    crate::wipe::wipe(&mut salt[..]);
    started(req.seq, slot::start(job, pid))
}

/// Start opening the file sent once, to compare it with the words held.
pub fn check(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some(c) = parse_check(req.payload) else { return encode_response(req.seq, EINVAL, &[]) };
    let Some(pid) = resolve_caller(c.pid, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let words = match words_of(store, c.wallet, pid) {
        Ok(w) => w,
        Err(e) => return encode_response(req.seq, e, &[]),
    };
    let job = Job::Check { file: c.file.to_vec(), password: c.password.to_vec(), words };
    started(req.seq, slot::start(job, pid))
}

/// What the caller's job came to, or EAGAIN while it runs.
pub fn poll(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some(p) = req.payload.get(..4).filter(|_| req.payload.len() == 4) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let Some(pid) = resolve_caller(u32::from_le_bytes([p[0], p[1], p[2], p[3]]), sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    match slot::poll(pid) {
        slot::Poll::Done(Done::Words(phrase, day)) => {
            encode_response(req.seq, 0, &answer(&restore::offer(store, pid, phrase, day)))
        }
        slot::Poll::Done(done) => encode_response(req.seq, 0, &answer(&done)),
        slot::Poll::Running => encode_response(req.seq, EAGAIN, &[]),
        slot::Poll::Another => encode_response(req.seq, EBUSY, &[]),
        slot::Poll::None => encode_response(req.seq, ENOENT, &[]),
    }
}
