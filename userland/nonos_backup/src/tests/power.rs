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

//! The power going off at every step of a save leaves the backup that was
//! kept before it or the new one, whole, and never a part of either.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::file;
use crate::disk::{finish, stage, Disk, Stopped, PATH};

/// RAM, what was kept, and the steps left before the power goes.
#[derive(Default, Clone)]
struct Fake {
    ram: BTreeMap<Vec<u8>, Vec<u8>>,
    kept: BTreeMap<Vec<u8>, Vec<u8>>,
    left: usize,
    refuse: Option<usize>,
    steps: usize,
    /// Reads give back one byte changed.
    garble: bool,
}

impl Fake {
    /// One more step, unless the power is gone or this step is refused.
    fn step(&mut self) -> bool {
        self.steps += 1;
        if self.left == 0 || self.refuse == Some(self.steps) {
            return false;
        }
        self.left -= 1;
        true
    }

    /// The power comes back: RAM holds what was kept.
    fn reboot(&mut self) {
        self.ram = self.kept.clone();
    }
}

impl Disk for Fake {
    fn write(&mut self, path: &[u8], data: &[u8]) -> bool {
        self.step() && self.ram.insert(path.to_vec(), data.to_vec()).map_or(true, |_| true)
    }
    fn keep(&mut self, path: &[u8]) -> bool {
        if !self.step() {
            return false;
        }
        match self.ram.get(path) {
            Some(d) => self.kept.insert(path.to_vec(), d.clone()).map_or(true, |_| true),
            None => false,
        }
    }
    fn read(&mut self, path: &[u8]) -> Option<Vec<u8>> {
        if !self.step() {
            return None;
        }
        let mut d = self.ram.get(path).cloned()?;
        if self.garble {
            d[0] ^= 1;
        }
        Some(d)
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> bool {
        if !self.step() {
            return false;
        }
        match self.ram.remove(from) {
            Some(d) => self.ram.insert(to.to_vec(), d).map_or(true, |_| true),
            None => false,
        }
    }
}

fn save(disk: &mut Fake, new: &[u8]) -> Result<(), Stopped> {
    let back = stage(disk, new)?;
    assert_eq!(back, new);
    finish(disk)
}

#[test]
fn a_save_cut_at_any_step_keeps_the_old_backup_or_the_new_one() {
    let (old, new) = (file(10), file(11));
    let mut whole = Fake { left: usize::MAX, ..Fake::default() };
    save(&mut whole, &new).unwrap();
    assert_eq!(whole.kept.get(PATH), Some(&new), "a whole save keeps the new file");
    let all = whole.steps;
    for start in [None, Some(&old)] {
        for left in 0..=all {
            let mut d = Fake { left, ..Fake::default() };
            if let Some(o) = start {
                d.kept.insert(PATH.to_vec(), o.clone());
                d.reboot();
            }
            let saved = save(&mut d, &new).is_ok();
            d.reboot();
            let kept = d.kept.get(PATH);
            assert!(kept == start || kept == Some(&new), "power gone after {left} steps");
            assert_eq!(saved, left == all, "said saved only when it was");
            if saved {
                assert_eq!(kept, Some(&new));
            }
        }
    }
}

#[test]
fn each_refused_step_stops_the_save_and_says_where() {
    let new = file(12);
    let want = [Stopped::Write, Stopped::Keep, Stopped::ReadBack, Stopped::Rename, Stopped::Keep];
    for (i, stopped) in want.iter().enumerate() {
        let mut d = Fake { left: usize::MAX, refuse: Some(i + 1), ..Fake::default() };
        assert_eq!(save(&mut d, &new), Err(*stopped), "step {}", i + 1);
        assert!(!d.kept.contains_key(PATH) || i == 4, "nothing named the backup before its step");
    }
    let mut garbled = Fake { left: usize::MAX, garble: true, ..Fake::default() };
    assert_eq!(save(&mut garbled, &new), Err(Stopped::ReadBack), "read back changed");
    assert!(!garbled.kept.contains_key(PATH));
    assert!(Stopped::ReadBack.said().contains("Nothing was saved"));
}
