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

//! A home made on a store with nothing in it, one an earlier run left, and
//! stores that cannot make it, through the rule the capsule runs
//! (capsule_linux file/private/home_rule.rs).

use std::collections::BTreeSet;

use crate::home_rule::{folders, make, take_away, Store, There};

const HOMES: &[u8] = b"/linux-home";
const AT: &[u8] = b"/linux-home/00ff";

/// A store of folders and files, as the vfs keeps them, which can refuse
/// to make, refuse to answer, or claim to make what it does not.
#[derive(Default)]
struct Mem {
    dirs: BTreeSet<Vec<u8>>,
    files: BTreeSet<Vec<u8>>,
    made: Vec<Vec<u8>>,
    full: bool,
    silent: bool,
    lies: bool,
    keeps: bool,
}

impl Store for Mem {
    fn mkdir(&mut self, dir: &[u8]) -> bool {
        self.made.push(dir.to_vec());
        if self.lies {
            return true;
        }
        if self.full || self.files.contains(dir) {
            return false;
        }
        self.dirs.insert(dir.to_vec());
        true
    }
    fn there(&mut self, path: &[u8]) -> There {
        match () {
            _ if self.silent => There::Unknown,
            _ if self.dirs.contains(path) => There::Folder,
            _ if self.files.contains(path) => There::File,
            _ => There::Missing,
        }
    }
    fn remove(&mut self, dir: &[u8]) {
        if !self.keeps {
            self.dirs.retain(|d| !d.starts_with(dir));
        }
    }
}

#[test]
fn a_first_start_makes_the_home_with_home_and_root_in_it() {
    let mut s = Mem::default();
    assert!(make(&mut s, HOMES, AT));
    for dir in folders(HOMES, AT) {
        assert!(s.dirs.contains(&dir), "{}", String::from_utf8_lossy(&dir));
    }
    assert!(s.dirs.contains(&b"/linux-home/00ff/root"[..]));
}

#[test]
fn a_home_an_earlier_run_left_is_taken_as_it_is() {
    let mut s = Mem::default();
    s.dirs.extend(folders(HOMES, AT));
    assert!(make(&mut s, HOMES, AT));
    assert!(s.made.is_empty(), "nothing is made again");
}

#[test]
fn a_store_that_cannot_make_it_keeps_the_program_from_starting() {
    let mut s = Mem { full: true, ..Mem::default() };
    assert!(!make(&mut s, HOMES, AT));
}

#[test]
fn a_store_that_says_it_made_a_folder_it_did_not_is_not_believed() {
    let mut s = Mem { lies: true, ..Mem::default() };
    assert!(!make(&mut s, HOMES, AT));
}

#[test]
fn a_file_where_the_root_folder_goes_is_no_home() {
    let mut s = Mem::default();
    s.dirs.extend(folders(HOMES, AT).into_iter().take(2));
    s.files.insert(b"/linux-home/00ff/root".to_vec());
    assert!(!make(&mut s, HOMES, AT));
}

#[test]
fn a_store_that_does_not_answer_is_no_home() {
    let mut s = Mem { silent: true, ..Mem::default() };
    assert!(!make(&mut s, HOMES, AT));
}

#[test]
fn a_home_taken_away_is_gone_only_when_the_store_says_so() {
    let mut s = Mem::default();
    assert!(make(&mut s, HOMES, AT));
    assert!(take_away(&mut s, AT));
    assert!(!s.dirs.iter().any(|d| d.starts_with(AT)));
    let mut kept = Mem { keeps: true, ..Mem::default() };
    assert!(make(&mut kept, HOMES, AT));
    assert!(!take_away(&mut kept, AT), "a home still there is not gone");
    let mut silent = Mem { silent: true, ..Mem::default() };
    assert!(!take_away(&mut silent, AT), "no answer is not gone");
}
