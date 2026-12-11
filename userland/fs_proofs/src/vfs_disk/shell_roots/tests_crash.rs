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

//! A crash at each point of a write, and what the next boot hands over:
//! before the write, after it and before the persist, at every sector of
//! the persist, and after it. The next boot finds the list as it was or
//! the new one whole, never a mix and never a shorter file.

use nonos_libc::disk;

use super::found::{find, Found};
use super::model::{boot, path, write, At, MAX};
use crate::vfs_disk::fixture::{bytes, image, install, refs, three, Layout};
use crate::vfs_disk::run::{digests, every_cut, load_counting};

/// A sealed list: 1021 bytes whatever it holds.
fn list(seed: u8) -> Vec<u8> {
    bytes(seed, 1021)
}

fn files(old: Option<&[u8]>) -> Vec<(String, Vec<u8>)> {
    let mut all = three();
    all.push((String::from("/nonos/lock/record"), bytes(8, 200)));
    all.extend(old.map(|o| (String::from(path()), o.to_vec())));
    all
}

/// What the next boot finds for the hand-over.
fn next_boot() -> Found {
    find(&mut boot(), MAX)
}

fn was(old: Option<&[u8]>) -> Found {
    old.map_or(Found::Absent, |o| Found::File(o.to_vec()))
}

#[test]
fn a_crash_before_the_persist_leaves_the_disk_as_it_was() {
    let (old, new) = (list(1), list(2));
    for old in [None, Some(&old[..])] {
        for stop in [At::Dirs, At::Unlink, At::Write, At::Persist] {
            install(&image(&refs(&files(old)), Layout::Installer));
            let before = disk::image();
            let mut shell = boot();
            shell.stop = Some(stop);
            let _ = write(&mut shell, &new);
            assert_eq!(disk::image(), before, "stopped at {stop:?}: the disk moved");
            assert_eq!(next_boot(), was(old), "stopped at {stop:?}");
        }
    }
}

#[test]
fn a_persist_cut_at_any_sector_leaves_the_old_list_or_the_new_one_whole() {
    let (old, new) = (list(1), list(2));
    for layout in [Layout::Installer, Layout::Packer] {
        for old in [None, Some(&old[..])] {
            let held = files(old);
            install(&image(&refs(&held), layout));
            let others = digests(&files(None));
            every_cut(&|| _ = write(&mut boot(), &new), &|cut, loaded| {
                let (got, refused) = loaded.expect("the store still loads");
                assert_eq!(refused, 0, "{layout:?} cut at {cut}: an entry left out as damaged");
                let found = next_boot();
                assert!(
                    found == was(old) || found == Found::File(new.clone()),
                    "{layout:?} cut at {cut}: the next boot hands over {found:?}"
                );
                let rest: Vec<_> = got.into_iter().filter(|(n, _, _)| n != path()).collect();
                assert_eq!(rest, others, "{layout:?} cut at {cut}: another record moved");
            });
            assert_eq!(next_boot(), Found::File(new.clone()), "after the persist");
            let (_, refused) = load_counting().expect("loads");
            assert_eq!(refused, 0);
        }
    }
}

#[test]
fn a_list_written_twice_is_on_the_disk_once_and_untouched_the_second_time() {
    let new = list(2);
    install(&image(&refs(&files(Some(&list(1)))), Layout::Installer));
    assert_eq!(write(&mut boot(), &new), Ok(()));
    let after = disk::image();
    // The same list offered once more, on a later boot.
    assert_eq!(write(&mut boot(), &new), Ok(()));
    assert_eq!(disk::image(), after, "the same list moved the disk");
    assert_eq!(next_boot(), Found::File(new));
}
