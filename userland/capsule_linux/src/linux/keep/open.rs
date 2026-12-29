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

//! Opening a kept home at the start of its program: its newest snapshot,
//! then each delta after it in order, each opened under the home's key at
//! the place it was sealed for. A record that does not open there (cut,
//! out of order, of another home or another key) or a delta missing from
//! the run refuses the whole home: the program does not start on a home
//! that is not the one it wrote. With no I/O of its own.

use alloc::vec::Vec;

use super::record::{apply, decode, hash, open, Files, Place, FIRST, HEAD};
use super::rule::{stand, Fault, Heads, Stand};
use super::wire::{name, DELTA, SNAPSHOT};

/// The data volume as an open reads it.
pub trait Disk: Heads {
    /// The whole of the linked file `name`, None when it is not there.
    fn whole(&mut self, name: &[u8]) -> Result<Option<Vec<u8>>, Fault>;
}

/// How far past the last delta a restart looks for one more: a delta there
/// means one before it is missing.
pub const PROBE: u64 = 16;

/// Why a home was not opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unopened {
    /// The disk could not be read.
    Disk,
    /// Record `seq` does not open where it stands, or its steps do not hold.
    Record(u64),
    /// Delta `seq` is not there, and one after it is.
    Missing(u64),
}

/// A home opened: its files, where it stands, the hash of its newest
/// record and how many deltas follow its snapshot, which its keeper goes on
/// from (keeper.rs Keeper::new).
#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub files: Files,
    pub stand: Stand,
    pub prev: [u8; 32],
    pub deltas: u64,
}

/// Where home `home` stands on `disk`.
pub fn standing<D: Disk + ?Sized>(disk: &mut D, home: &[u8; 8]) -> Result<Stand, Unopened> {
    stand(disk, home).map_err(|Fault| Unopened::Disk)
}

/// Home `home`, standing at `stand`, opened under `key`, its files at most
/// `most` bytes each.
pub fn open_home<D: Disk + ?Sized>(
    disk: &mut D,
    home: &[u8; 8],
    key: &[u8; 32],
    stand: Stand,
    most: u64,
) -> Result<Opened, Unopened> {
    let at = Home { id: home, key, most };
    let mut files = Files::new();
    let (mut prev, mut deltas) = (FIRST, 0u64);
    let first = match stand.snapshot {
        Some(s) => {
            let sealed = take(disk, &at, SNAPSHOT, s, FIRST, &mut files)?;
            prev = hash(&sealed);
            s + 1
        }
        None => 1,
    };
    let last = stand.last.unwrap_or(0);
    for seq in first..=last {
        let sealed = take(disk, &at, DELTA, seq, prev, &mut files)?;
        prev = hash(&sealed);
        deltas += 1;
    }
    // The run of deltas ends at the first one missing; one past it means a
    // delta taken away from the middle.
    let gap = last.max(first - 1) + 1;
    for seq in gap + 1..=gap + PROBE {
        if disk.head(&name(home, DELTA, seq), HEAD).map_err(|Fault| Unopened::Disk)?.is_some() {
            return Err(Unopened::Missing(gap));
        }
    }
    Ok(Opened { files, stand, prev, deltas })
}

/// The home being opened: its id, its key, and the most a file holds.
struct Home<'a> {
    id: &'a [u8; 8],
    key: &'a [u8; 32],
    most: u64,
}

/// Record `kind` `seq` of `home`, chained to `prev`, opened and its steps
/// taken over `files`; the sealed bytes, for the next one's chain.
fn take<D: Disk + ?Sized>(
    disk: &mut D,
    home: &Home<'_>,
    kind: u8,
    seq: u64,
    prev: [u8; 32],
    files: &mut Files,
) -> Result<Vec<u8>, Unopened> {
    let at = name(home.id, kind, seq);
    let sealed = disk.whole(&at).map_err(|Fault| Unopened::Disk)?.ok_or(Unopened::Missing(seq))?;
    let place = Place { home: *home.id, kind, seq, prev };
    let plain = open(home.key, &place, &sealed).map_err(|_| Unopened::Record(seq))?;
    let steps = decode(&plain).ok_or(Unopened::Record(seq))?;
    apply(files, &steps, home.most).map_err(|_| Unopened::Record(seq))?;
    Ok(sealed)
}
