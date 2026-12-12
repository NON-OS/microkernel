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

//! What the store held under the name when the hand-over was made, and the
//! check before the shell first touches the file: the store has loaded the
//! disk whole and still shows exactly that. A disk can bind after the
//! hand-over (a stick found late), and a list it holds was never handed
//! over; the store keeps its own copy of a name it already has, so a write
//! made before the disk was in would replace that list unseen. The shell
//! therefore writes only over the record it handed over itself.

use alloc::vec::Vec;

use super::files::{Files, Read, Size};
use super::keep::Fail;

/// The store codes of a disk whose whole table was walked (capsule_vfs
/// blk/status.rs): all there, or all there but entries left out as damaged.
pub const WALKED: [u32; 2] = [0, 9];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Seen {
    /// No file was there.
    #[default]
    Nothing,
    /// These bytes were there.
    List(Vec<u8>),
}

/// What was handed over, and whether the check has passed since; once
/// it has, each list this shell wrote and persisted in its place.
#[derive(Default)]
pub struct Guard {
    seen: Seen,
    clear: bool,
}

impl Guard {
    pub fn new(seen: Seen) -> Guard {
        Guard { seen, clear: false }
    }

    /// The list this shell knows the disk holds.
    pub fn on_disk(&self) -> &Seen {
        &self.seen
    }

    /// `bytes` were written and persisted, past the check.
    pub fn landed(&mut self, bytes: &[u8]) {
        self.seen = Seen::List(bytes.to_vec());
    }

    /// Pass once the store shows what was handed over. From then on the
    /// file in the store is the one this shell wrote, and the store, all
    /// loaded, adopts nothing more.
    pub fn pass(&mut self, files: &mut impl Files) -> Result<(), Fail> {
        if !self.clear {
            unmoved(files, &self.seen)?;
            self.clear = true;
        }
        Ok(())
    }
}

fn unmoved(files: &mut impl Files, seen: &Seen) -> Result<(), Fail> {
    match files.store() {
        Some((code, true, _)) if WALKED.contains(&code) => {}
        _ => return Err(Fail::Store),
    }
    match (files.size(), seen) {
        (Size::NoAnswer, _) => Err(Fail::Store),
        (Size::Absent, Seen::Nothing) => Ok(()),
        (Size::Is(n), Seen::List(was)) if n == was.len() as u64 => {
            match files.read(was.len() + 1) {
                Read::Bytes(now) if now == *was => Ok(()),
                Read::NoAnswer => Err(Fail::Store),
                _ => Err(Fail::Stranger),
            }
        }
        _ => Err(Fail::Stranger),
    }
}
