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

//! The records the boot asks about first lead the walk and are handed over
//! as soon as they verify, before the rest of the store is read.

use super::blk::load::{Load, Step};
use super::fixture::{bytes, image, install, refs, Layout};

/// A store with the setup and settings records behind a program large enough
/// to take many read chunks, as a Linux tree is.
fn records_last() -> Vec<(String, Vec<u8>)> {
    vec![
        (String::from("/capsules/demo.elf"), bytes(2, 400_000)),
        (String::from("/linux/etc/passwd"), bytes(3, 900)),
        (String::from("/nonos/setup/done"), bytes(4, 12)),
        (String::from("/nonos/settings/values"), bytes(5, 200)),
    ]
}

fn names(staged: &[super::blk::store::StoreEntry]) -> Vec<&str> {
    staged.iter().map(|e| e.name.as_str()).collect()
}

#[test]
fn the_records_are_handed_over_before_the_rest_is_read() {
    install(&image(&refs(&records_last()), Layout::Installer));
    let mut load = Load::begin().expect("the store loads");
    let early = loop {
        if let Some(early) = load.take_early() {
            break early;
        }
        match load.step_for(0) {
            Step::More => {}
            Step::Done(..) => panic!("the whole store was read before the records came out"),
            Step::Failed(e) => panic!("{e:?}"),
        }
    };
    let got = names(&early);
    assert!(got.contains(&"/nonos/setup/done") && got.contains(&"/nonos/settings/values"));
    assert!(!got.contains(&"/capsules/demo.elf"), "the program was read first");
    assert!(load.take_early().is_none(), "handed over twice");

    let rest = loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(rest, refused) => break (rest, refused),
            Step::Failed(e) => panic!("{e:?}"),
        }
    };
    assert_eq!(rest.1, 0);
    let rest_names = names(&rest.0);
    assert_eq!(rest_names, ["/capsules/demo.elf", "/linux/etc/passwd"], "the rest in table order");
}

#[test]
fn a_store_without_the_records_says_so_at_once() {
    let files = vec![(String::from("/capsules/demo.elf"), bytes(2, 400_000))];
    install(&image(&refs(&files), Layout::Packer));
    let mut load = Load::begin().expect("the store loads");
    assert_eq!(load.take_early().map(|e| e.len()), Some(0), "nothing to wait for");
}

#[test]
fn every_file_still_loads_whatever_the_order() {
    let files = records_last();
    install(&image(&refs(&files), Layout::Packer));
    let mut got = super::run::load().expect("the store loads");
    got.sort();
    let mut want = files.clone();
    want.sort();
    assert_eq!(got, want);
}
