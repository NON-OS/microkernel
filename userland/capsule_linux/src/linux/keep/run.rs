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

//! The kept home of this run, while one is open: the file layer tells it
//! what changed under the home's folders, and an fsync there returns only
//! once the delta is on the disk (EIO when it is not). With no kept home
//! open, as in a live session, every call here does nothing.

use core::cell::RefCell;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use nonos_app_skeleton::discover::lookup_service;

use nonos_serve_wire::boxed::{SAVED_DONE, SAVED_NOT_YET, SAVED_UNFINISHED};
use nonos_serve_wire::save::{NOTHING_KEPT, NOT_SAVED, SAVED as SAVED_NOW};

use super::client::{Client, KEEP_ROLE};
use super::dirty::Dirty;
use super::keeper::{kept_state, Keeper, Unkept};
use super::key::{home_key, start_keeping, wipe, Forget};
use super::open::{open_home, standing, Disk};
use super::record::NONCE;
use super::ring::KeyRing;
use super::rule::FILE_MAX;
use super::wire::{home_id, name, KEY};
use crate::linux::abi::errno;

struct Held(RefCell<Option<Keeper>>);

// SAFETY: only the serve loop reaches the file layer; a guest only traps into it.
unsafe impl Sync for Held {}

static KEEPER: Held = Held(RefCell::new(None));

/// How the last save of the kept home went (nonos_serve_wire SAVED_*).
static SAVED: AtomicU8 = AtomicU8::new(SAVED_NOT_YET);

/// Whether the chats are kept, and how the last save went: the answer to
/// the window's KEEP call.
pub fn state() -> [u8; 2] {
    let near = KEEPER.0.borrow().as_ref().map(Keeper::near);
    kept_state(near, SAVED.load(Relaxed))
}

/// The whole of the kept home on the disk now, as one snapshot: once the
/// screen locks, before Power Off (nonos_serve_wire::save) and when its
/// program stops. What the program has written and not yet synced is in
/// it too. A home with nothing new since its last snapshot is left as it is.
pub fn save_now() -> u8 {
    let mut held = KEEPER.0.borrow_mut();
    let Some(k) = held.as_mut() else { return NOTHING_KEPT };
    if k.settled() {
        return SAVED_NOW;
    }
    let (Some(n), Some(files)) = (nonce(), crate::linux::file::home_files()) else {
        SAVED.store(SAVED_UNFINISHED, Relaxed);
        return NOT_SAVED;
    };
    let mut client = Client { home: k.home() };
    match k.snapshot(&files, &mut || n, &mut client) {
        Ok(()) => {
            k.dirty = Dirty::default();
            SAVED.store(SAVED_DONE, Relaxed);
            SAVED_NOW
        }
        Err(_) => {
            SAVED.store(SAVED_UNFINISHED, Relaxed);
            NOT_SAVED
        }
    }
}

/// The person chose to keep the home of listing `package`: kept from now
/// on, its whole as the first record (key.rs start_keeping).
pub fn keep_on(package: &str) -> Result<(), ()> {
    if active() {
        return Ok(());
    }
    keep_role().ok_or(())?;
    let files = crate::linux::file::home_files().ok_or(())?;
    let n = nonce().ok_or(())?;
    let home = home_id(package.as_bytes());
    let mut ring = KeyRing { listing: package.as_bytes(), seq: 1 };
    let k = start_keeping(&mut Client { home }, &mut ring, &home, &files, &mut || n);
    begin(k.map_err(drop)?);
    SAVED.store(SAVED_DONE, Relaxed);
    Ok(())
}

/// The person chose to keep the home of listing `package` no more: its
/// keeper ends, its key wiped, and the disk holds nothing of it after.
pub fn forget(package: &str) -> Result<(), ()> {
    end();
    SAVED.store(SAVED_NOT_YET, Relaxed);
    let home = home_id(package.as_bytes());
    let mut client = Client { home };
    if keep_role().is_some() && client.forget() {
        return Ok(());
    }
    // With no keep role to ask, a home with no key beside it is forgotten.
    match client.whole(&name(&home, KEY, 0)) {
        Ok(None) => Ok(()),
        _ => Err(()),
    }
}

/// A kept home opened (keep/open.rs): from now on its writes are kept.
pub fn begin(k: Keeper) {
    *KEEPER.0.borrow_mut() = Some(k);
}

/// How long a start waits for its keep role, which starts beside it.
const KEEP_WAIT: u32 = 50;
const KEEP_STEP_MS: u64 = 100;

/// The keep role of this run, once it is up; None when the run has none.
fn keep_role() -> Option<()> {
    for _ in 0..KEEP_WAIT {
        if lookup_service(KEEP_ROLE).is_some() {
            return Some(());
        }
        nonos_libc::mk_idle_ms(KEEP_STEP_MS);
    }
    None
}

/// The kept home of listing `package` opened into the run's own home, once
/// the store holds the home's root (file/private/home.rs): its files laid
/// down as the disk holds them, and its keeper begun. A home is kept only
/// once the person chose to keep it, and its key is beside it from then
/// on: Ok(false), keeping nothing, for a home with no key beside it,
/// whatever records the disk holds without one. Err when the home is kept
/// and does not open; the program must not start on another.
pub fn open(package: &str) -> Result<bool, ()> {
    if active() {
        return Ok(true);
    }
    let home = home_id(package.as_bytes());
    let mut client = Client { home };
    if client.whole(&name(&home, KEY, 0)).map_err(drop)?.is_none() {
        return Ok(false);
    }
    let stand = standing(&mut client, &home).map_err(drop)?;
    if keep_role().is_none() {
        return Err(());
    }
    let mut ring = KeyRing { listing: package.as_bytes(), seq: 1 };
    let Ok(mut key) = home_key(&mut client, &mut ring, &home, stand) else {
        return Err(());
    };
    let opened = open_home(&mut client, &home, &key, stand, FILE_MAX);
    let Ok(o) = opened else {
        wipe(&mut key);
        return Err(());
    };
    if !crate::linux::file::place_home(&o.files) {
        wipe(&mut key);
        return Err(());
    }
    let mut k = Keeper::new(home, key, o.stand, o.prev, o.deltas);
    k.sized_as(o.files.iter().map(|(p, b)| (p.as_slice(), b.len() as u64)));
    begin(k);
    wipe(&mut key);
    SAVED.store(SAVED_DONE, Relaxed);
    Ok(true)
}

/// The kept home closed, its program stopped: its key wiped at once, and
/// the keeper let go of.
pub fn end() {
    if let Some(mut k) = KEEPER.0.borrow_mut().take() {
        k.wipe_key();
    }
}

pub fn active() -> bool {
    KEEPER.0.borrow().is_some()
}

/// Whether a write to `path` is one a kept home keeps.
pub fn wants(path: &[u8]) -> bool {
    active() && crate::linux::file::in_home(path)
}

fn with(path: &[u8], f: impl FnOnce(&mut Keeper)) {
    if !crate::linux::file::in_home(path) {
        return;
    }
    if let Some(k) = KEEPER.0.borrow_mut().as_mut() {
        f(k);
    }
}

pub fn wrote(path: &[u8], at: u64, len: usize) {
    with(path, |k| k.dirty.wrote(path, at, len as u64));
}

pub fn sized(path: &[u8], len: u64) {
    with(path, |k| k.dirty.sized(path, len));
}

pub fn removed(path: &[u8]) {
    with(path, |k| k.dirty.removed(path));
}

pub fn renamed(from: &[u8], to: &[u8]) {
    match (crate::linux::file::in_home(from), crate::linux::file::in_home(to)) {
        (true, true) => with(from, |k| k.dirty.renamed(from, to)),
        // Out of the home it is gone from it; into it, it is written there.
        (true, false) => removed(from),
        (false, true) => with(to, |k| k.dirty.sized(to, 0)),
        (false, false) => {}
    }
}

/// A nonce drawn at random, or None: with no randomness there is no record,
/// since a nonce must never repeat under a key.
fn nonce() -> Option<[u8; NONCE]> {
    let mut n = [0u8; NONCE];
    (nonos_libc::random_fill(&mut n) >= 0).then_some(n)
}

/// An fsync of `path` (None for a folder) whose bytes are now `data`: what
/// changed in the kept home is on the disk when this returns Ok. One fsync
/// makes one record, which takes the one nonce drawn for it.
pub fn synced(path: Option<&[u8]>, data: &[u8]) -> Result<(), i64> {
    if path.is_some_and(|p| !crate::linux::file::in_home(p)) {
        return Ok(());
    }
    let mut held = KEEPER.0.borrow_mut();
    let Some(k) = held.as_mut() else { return Ok(()) };
    if k.dirty.is_clean() {
        return Ok(());
    }
    let n = nonce().ok_or(errno::EIO)?;
    let mut client = Client { home: k.home() };
    // A home with as many deltas as a restart reads takes a snapshot of the
    // whole of it instead, which holds this fsync's changes too.
    let kept = if k.full() {
        let files = crate::linux::file::home_files().ok_or(errno::EIO)?;
        let done = k.snapshot(&files, &mut || n, &mut client);
        if done.is_ok() {
            k.dirty = Dirty::default();
        }
        done
    } else {
        k.sync(path, data, &mut || n, &mut client)
    };
    SAVED.store(if kept.is_ok() { SAVED_DONE } else { SAVED_UNFINISHED }, Relaxed);
    // A home past its room takes no more, as a full disk takes none.
    kept.map_err(|why| if why == Unkept::Room { errno::ENOSPC } else { errno::EIO })
}
