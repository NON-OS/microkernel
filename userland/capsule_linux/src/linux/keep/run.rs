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

use nonos_app_skeleton::discover::lookup_service;

use super::client::{Client, KEEP_ROLE};
use super::dirty::Dirty;
use super::disk::ReadDisk;
use super::keeper::Keeper;
use super::key::{home_key, wipe};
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
    let mut disk = ReadDisk;
    if disk.whole(&name(&home, KEY, 0)).map_err(drop)?.is_none() {
        return Ok(false);
    }
    let stand = standing(&mut disk, &home).map_err(drop)?;
    if keep_role().is_none() {
        return Err(());
    }
    let mut client = Client { home };
    let mut ring = KeyRing { listing: package.as_bytes(), seq: 1 };
    let Ok(mut key) = home_key(&mut disk, &mut client, &mut ring, &home, stand) else {
        return Err(());
    };
    let opened = open_home(&mut disk, &home, &key, stand, FILE_MAX);
    let Ok(o) = opened else {
        wipe(&mut key);
        return Err(());
    };
    if !crate::linux::file::place_home(&o.files) {
        wipe(&mut key);
        return Err(());
    }
    begin(Keeper::new(home, key, o.stand, o.prev, o.deltas));
    wipe(&mut key);
    Ok(true)
}

/// The kept home closed: its key goes with the keeper.
pub fn end() {
    KEEPER.0.borrow_mut().take();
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
    if k.full() {
        let files = crate::linux::file::home_files().ok_or(errno::EIO)?;
        k.snapshot(&files, &mut || n, &mut client).map_err(|_| errno::EIO)?;
        k.dirty = Dirty::default();
        return Ok(());
    }
    k.sync(path, data, &mut || n, &mut client).map_err(|_| errno::EIO)
}
