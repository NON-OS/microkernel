// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The file steps of the reviews and of the review key, on any disk: the
//! market runs them on vfs (vfs_disk.rs), the tests on a disk that fails
//! at the step they name.

use alloc::vec::Vec;

use super::files::{DIR, KEY, KEY_ASIDE, KEY_READ_MOST, KEY_SIDE};

pub type Done = Result<(), &'static str>;

pub trait Disk {
    fn mkdir(&mut self, path: &[u8]) -> Done;
    fn unlink(&mut self, path: &[u8]) -> Done;
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Done;
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Done;
    fn persist(&mut self, path: &[u8]) -> Done;
    /// Whether `path` is there; Err when that cannot be told now.
    fn exists(&mut self, path: &[u8]) -> Result<bool, &'static str>;
    fn read_file(&mut self, path: &[u8], cap: u32) -> Result<Vec<u8>, &'static str>;
}

/// `data` in place of `path`, or `path` as it was: written to `side`
/// first, then renamed over `path` in one step.
pub fn write<D: Disk>(d: &mut D, path: &[u8], side: &[u8], data: &[u8]) -> Done {
    let _ = d.mkdir(DIR);
    let _ = d.unlink(side);
    d.write_file(side, data)?;
    d.rename(side, path)?;
    d.persist(path)
}

/// The bytes of `path`, empty when it is not there; None to ask again.
pub fn read_whole<D: Disk>(d: &mut D, path: &[u8], max: usize) -> Option<Vec<u8>> {
    match d.exists(path) {
        Err(_) => None,
        Ok(false) => Some(Vec::new()),
        Ok(true) => {
            // One byte past the cap, so a longer file is refused, never cut.
            let cap = u32::try_from(max).map_or(u32::MAX, |c| c.saturating_add(1));
            d.read_file(path, cap).ok()
        }
    }
}

/// What the file of the review key holds.
#[derive(Debug, PartialEq, Eq)]
pub enum KeyFile {
    Absent,
    Seed([u8; 32]),
    /// Not a key: kept whole at `KEY_ASIDE`, and a new key is made.
    SetAside,
}

/// The kept key; None when it cannot be read now, or is not a key and
/// could not be set aside, so it is asked again and never written over.
pub fn read_key<D: Disk>(d: &mut D) -> Option<KeyFile> {
    let raw = read_whole(d, KEY, KEY_READ_MOST)?;
    if raw.is_empty() {
        return Some(KeyFile::Absent);
    }
    if let Ok(seed) = <[u8; 32]>::try_from(&raw[..]) {
        return Some(KeyFile::Seed(seed));
    }
    write(d, KEY_ASIDE, KEY_SIDE, &raw).ok().map(|()| KeyFile::SetAside)
}

/// A new seed kept before it is used; when it did not reach the disk it
/// is taken back, so no review is signed by a key the next boot lacks.
pub fn keep_key<D: Disk>(d: &mut D, seed: &[u8; 32]) -> Done {
    write(d, KEY, KEY_SIDE, seed).inspect_err(|_| {
        let _ = d.unlink(KEY);
    })
}
