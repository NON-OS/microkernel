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

//! A City save cut off at each of its steps (capsule_city city/save_steps.rs)
//! never loses the last good save: the log at the save's name is the last
//! good one or the new one, whole, and the recordings list holds it once.

use std::collections::BTreeMap;

use city_proofs::city::save_steps::{due, part_of, save_steps, Files};

const DIR: &[u8] = b"/home/.city";
const PATH: &[u8] = b"/home/.city/00ff.nevl";
const GOOD: &[u8] = b"the last good save, whole";
const NEW: &[u8] = b"the new save, a little longer, whole";

/// The file service in memory; the `cut`th call fails, as a save stopped
/// there, and a write stopped leaves half of what it was given.
struct Disk {
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    dirs: Vec<Vec<u8>>,
    calls: usize,
    cut: Option<usize>,
}

impl Disk {
    fn with_good_save(cut: Option<usize>) -> Disk {
        let files = BTreeMap::from([(PATH.to_vec(), GOOD.to_vec())]);
        Disk { files, dirs: vec![DIR.to_vec()], calls: 0, cut }
    }
    fn stopped(&mut self) -> bool {
        self.calls += 1;
        self.cut == Some(self.calls)
    }
    /// The names the recordings list reads (recordings.rs: ending `.nevl`).
    fn listed(&self) -> Vec<&[u8]> {
        self.files.keys().filter(|p| p.ends_with(b".nevl")).map(|p| p.as_slice()).collect()
    }
}

impl Files for Disk {
    fn exists(&mut self, path: &[u8]) -> bool {
        self.files.contains_key(path) || self.dirs.iter().any(|d| d == path)
    }
    fn make_dir(&mut self, dir: &[u8]) -> Result<(), &'static str> {
        if self.stopped() {
            return Err("cut");
        }
        if self.dirs.iter().any(|d| d == dir) {
            return Err("exists");
        }
        self.dirs.push(dir.to_vec());
        Ok(())
    }
    fn unlink(&mut self, path: &[u8]) -> Result<(), &'static str> {
        if self.stopped() {
            return Err("cut");
        }
        self.files.remove(path).map(|_| ()).ok_or("missing")
    }
    fn write(&mut self, path: &[u8], data: &[u8]) -> Result<(), &'static str> {
        if self.stopped() {
            self.files.insert(path.to_vec(), data[..data.len() / 2].to_vec());
            return Err("cut");
        }
        self.files.insert(path.to_vec(), data.to_vec());
        Ok(())
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), &'static str> {
        if self.stopped() {
            return Err("cut");
        }
        let data = self.files.remove(from).ok_or("missing")?;
        self.files.insert(to.to_vec(), data);
        Ok(())
    }
    fn persist(&mut self, _path: &[u8]) -> Result<(), &'static str> {
        if self.stopped() {
            return Err("cut");
        }
        Ok(())
    }
}

#[test]
fn a_save_cut_off_at_any_step_keeps_the_last_good_save() {
    let whole = {
        let mut d = Disk::with_good_save(None);
        save_steps(&mut d, DIR, PATH, NEW, true).expect("a save not cut off");
        d.calls
    };
    for cut in 1..=whole {
        let mut d = Disk::with_good_save(Some(cut));
        let saved = save_steps(&mut d, DIR, PATH, NEW, true);
        let kept = d.files.get(PATH).map(Vec::as_slice);
        // A folder that would not be made but is there is no cut: the save goes on.
        if saved.is_ok() {
            assert_eq!(kept, Some(NEW), "step {cut}: a save said done holds the new log");
        }
        assert!(kept == Some(GOOD) || kept == Some(NEW), "step {cut}: the save is {kept:?}");
        assert_eq!(d.listed(), [PATH], "step {cut}: one recording, never a part");
    }
}

#[test]
fn a_whole_save_takes_the_place_of_the_last_and_leaves_no_part() {
    let mut d = Disk::with_good_save(None);
    save_steps(&mut d, DIR, PATH, NEW, true).unwrap();
    assert_eq!(d.files.get(PATH).map(Vec::as_slice), Some(NEW));
    assert!(!d.files.contains_key(&part_of(PATH)));
}

#[test]
fn a_part_a_cut_save_left_is_written_again_by_the_next() {
    let mut d = Disk::with_good_save(Some(3));
    let _ = save_steps(&mut d, DIR, PATH, NEW, true);
    assert!(d.files.contains_key(&part_of(PATH)), "the cut write left a part");
    d.cut = None;
    save_steps(&mut d, DIR, PATH, NEW, true).unwrap();
    assert_eq!(d.files.get(PATH).map(Vec::as_slice), Some(NEW));
    assert_eq!(d.listed(), [PATH]);
}

#[test]
fn the_first_save_makes_its_folder_and_an_amnesic_boot_does_not_persist() {
    let mut d = Disk { files: BTreeMap::new(), dirs: vec![], calls: 0, cut: Some(4) };
    // make_dir, write, rename: the fourth call would be persist.
    assert!(save_steps(&mut d, DIR, PATH, NEW, false).is_ok());
    assert_eq!(d.files.get(PATH).map(Vec::as_slice), Some(NEW));
}

/// The tick saves a log that has grown once every half minute; closing the
/// window saves one that has grown at once, so the last seconds of play are
/// kept; a log that has not grown is never saved again.
#[test]
fn a_grown_log_is_saved_on_the_half_minute_and_as_the_window_closes() {
    const EVERY: u64 = 30_000;
    let at = |now| (10_000, now, EVERY);
    assert!(!due(500, 400, at(10_000 + EVERY - 1), false), "too soon on the tick");
    assert!(due(500, 400, at(10_000 + EVERY), false), "on the half minute");
    assert!(due(500, 400, at(10_001), true), "a second after a save, closing");
    assert!(!due(400, 400, at(10_000 + EVERY), false), "not grown, on the tick");
    assert!(!due(400, 400, at(10_001), true), "not grown, closing");
}
