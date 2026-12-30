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

//! Keeping a file on this computer at the person's word, and taking its
//! kept copy off the disk. Nothing is kept unless the person asks: these run
//! only from the two actions of the selection band.
//!
//! The store lets only the program that made a file keep it. A file Files
//! did not make, one the Editor saved or one a power off brought back, is
//! first made Files' own the way a pick's save is: copied whole beside its
//! place under a part name, then moved over it. Its bytes are as they were.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::KeptAs;
use nonos_pick_wire::{E_FULL, E_IO, E_SHUT};

use super::disk::{Disk, Said};
use super::full_words::{no_space, read_only, CAN_ONLY_READ};

/// The client's words for a store that refused the caller.
const ACCESS_DENIED: &str = "access denied";

/// Asked on a start that keeps nothing, as a live stick.
pub const SHUT: &[u8] =
    b"Keeping is shut: this computer was started so that nothing is kept after power off";
pub const KEPT: &[u8] = b"Kept: it will be here after power off";
pub const FORGOT: &[u8] = b"Removed from disk: it will be gone at power off";
pub const NOTHING: &[u8] = b"Select a file or folder to keep";
/// A keep the room for kept files had no room for: that room is a fixed part
/// of the disk however large the disk is (nonos_disk_map container.rs), and
/// a copy kept before stands as it was.
pub const KEEP_FULL: &[u8] =
    b"The room for kept files is full: nothing more was kept, and what was kept before is as it was";
pub const SOME_NOT_KEPT: &[u8] = b"Some files could not be kept";
pub const SOME_NOT_REMOVED: &[u8] = b"Some files could not be removed from disk";

/// A long status said in fewer words, each shorter than the one before, for
/// a footer too narrow for it whole: the footer takes the first that fits.
pub fn shorter(status: &[u8]) -> &'static [&'static str] {
    match status {
        s if s == SHUT => &[
            "Keeping is shut: nothing is kept after power off",
            "Keeping is shut on this start",
            "Keeping is shut",
        ],
        s if s == KEEP_FULL => {
            &["The room for kept files is full: nothing more was kept", "Kept files are full"]
        }
        s if s == FORGOT => &["Removed from disk: gone at power off", "Removed from disk"],
        _ => &[],
    }
}

/// What a power off does to a file, as its row says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Kept,
    Older,
    Gone,
}

impl Sign {
    pub fn words(self) -> &'static str {
        match self {
            Sign::Kept => "kept after power off",
            Sign::Older => "an older copy is kept",
            Sign::Gone => "gone at power off",
        }
    }

    /// The same said in fewer words, for a column too narrow for `words`.
    pub fn short(self) -> &'static str {
        match self {
            Sign::Kept => "kept",
            Sign::Older => "older copy kept",
            Sign::Gone => "not kept",
        }
    }
}

/// The sign of the file `label` among the folder's `kept`; a folder has none.
pub fn sign(kept: &BTreeMap<String, KeptAs>, label: &str, is_dir: bool) -> Option<Sign> {
    if is_dir {
        return None;
    }
    Some(match kept.get(label.trim_end_matches('/')) {
        Some(KeptAs::Same) => Sign::Kept,
        Some(KeptAs::Older) => Sign::Older,
        None => Sign::Gone,
    })
}

/// The kept files of the folder `dir`, by name; none when the store gives no answer.
pub fn kept_map(disk: &mut impl Disk, dir: &str) -> BTreeMap<String, KeptAs> {
    let mut out = BTreeMap::new();
    for (name, how) in disk.kept_in(dir.trim_end_matches('/').as_bytes()).unwrap_or_default() {
        if let Ok(name) = String::from_utf8(name) {
            out.insert(name, how);
        }
    }
    out
}

/// Keep each file of `items`, a whole path and whether it is a folder, and
/// every file below each folder. `keeps` is whether this start keeps.
pub fn keep_on(disk: &mut impl Disk, keeps: bool, items: &[(String, bool)]) -> &'static [u8] {
    act(disk, keeps, items, keep_one, KEPT, SOME_NOT_KEPT)
}

/// Take the kept copy of each file of `items` off the disk, as `keep_on` walks them.
pub fn forget_on(disk: &mut impl Disk, keeps: bool, items: &[(String, bool)]) -> &'static [u8] {
    act(disk, keeps, items, forget_one, FORGOT, SOME_NOT_REMOVED)
}

type One<D> = fn(&mut D, &[u8]) -> Said;

fn act<D: Disk>(
    disk: &mut D,
    keeps: bool,
    items: &[(String, bool)],
    one: One<D>,
    done: &'static [u8],
    some: &'static [u8],
) -> &'static [u8] {
    if !keeps {
        return SHUT;
    }
    if items.is_empty() {
        return NOTHING;
    }
    let mut first: Option<&'static str> = None;
    for (path, is_dir) in items {
        let path = path.trim_end_matches('/').as_bytes();
        let files = if *is_dir { disk.files_below(path) } else { Ok(alloc::vec![path.to_vec()]) };
        let files = match files {
            Ok(f) => f,
            Err(e) => {
                first.get_or_insert(e);
                continue;
            }
        };
        for file in files {
            if let Err(e) = one(disk, &file) {
                first.get_or_insert(e);
            }
        }
    }
    match first {
        None => done,
        Some(e) if no_space(e) => KEEP_FULL,
        Some(e) if read_only(e) => CAN_ONLY_READ,
        Some(_) => some,
    }
}

/// The file at `path` kept for a program that asked Files, once the person
/// said yes in Files: Err with the pick status that says why it was not.
pub fn keep_asked(disk: &mut impl Disk, keeps: bool, path: &[u8]) -> Result<(), u8> {
    if !keeps {
        return Err(E_SHUT);
    }
    keep_one(disk, path).map_err(|e| if no_space(e) { E_FULL } else { E_IO })
}

fn keep_one<D: Disk>(disk: &mut D, path: &[u8]) -> Said {
    match disk.keep(path) {
        Err(ACCESS_DENIED) => {
            take_over(disk, path)?;
            disk.keep(path)
        }
        said => said,
    }
}

fn forget_one<D: Disk>(disk: &mut D, path: &[u8]) -> Said {
    match disk.forget(path) {
        Err(ACCESS_DENIED) => {
            take_over(disk, path)?;
            disk.forget(path)
        }
        said => said,
    }
}

/// The file at `path` made Files' own: copied whole to a part name beside
/// it and moved over it, or left as it was.
fn take_over<D: Disk>(disk: &mut D, path: &[u8]) -> Said {
    let part = part_of(path);
    let _ = disk.unlink(&part);
    disk.copy(path, &part, false)?;
    disk.rename(&part, path).inspect_err(|_| {
        let _ = disk.unlink(&part);
    })
}

/// `dir/.name.part` for `dir/name`, as a pick's save names its part.
pub fn part_of(path: &[u8]) -> Vec<u8> {
    let at = path.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
    let mut part = path[..at].to_vec();
    part.push(b'.');
    part.extend_from_slice(&path[at..]);
    part.extend_from_slice(b".part");
    part
}
