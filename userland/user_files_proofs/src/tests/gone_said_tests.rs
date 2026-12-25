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

//! A person's file written to a drive pulled out: the kernel answers each
//! write ENODEV, and the broker's capsule says once, in plain words, that
//! the drive was removed and the file was not saved; once more only after
//! a write has landed again (capsule_user_files gone_said.rs).

#[path = "../../../capsule_user_files/src/gone_said.rs"]
mod gone_said;

use gone_said::{said, GONE};
use nonos_user_files::errno::{EIO, ENODEV, ENOSPC};

#[test]
fn the_first_write_a_pulled_drive_refuses_says_so_in_plain_words() {
    assert_eq!(said(false, &Err(ENODEV)), (true, Some(GONE)));
    assert_eq!(GONE, b"[USER-FILES] The drive was removed; the file was not saved");
}

#[test]
fn a_file_of_many_chunks_says_it_once() {
    let mut gone = false;
    let mut lines = 0;
    for _ in 0..64 {
        let (g, line) = said(gone, &Err(ENODEV));
        gone = g;
        lines += usize::from(line.is_some());
    }
    assert_eq!(lines, 1);
}

#[test]
fn a_write_that_lands_has_the_next_pull_said_again() {
    let (gone, _) = said(false, &Err(ENODEV));
    let (gone, line) = said(gone, &Ok(()));
    assert_eq!((gone, line), (false, None));
    assert_eq!(said(gone, &Err(ENODEV)), (true, Some(GONE)));
}

#[test]
fn every_other_refusal_says_nothing_and_changes_nothing() {
    for e in [EIO, ENOSPC] {
        assert_eq!(said(false, &Err(e)), (false, None), "{e}");
        assert_eq!(said(true, &Err(e)), (true, None), "{e}");
    }
}

#[test]
fn the_capsule_says_the_line_from_its_writes() {
    let volume = include_str!("../../../capsule_user_files/src/volume.rs");
    assert!(volume.contains("crate::gone_said::said(GONE.load(Ordering::Relaxed), &r)"));
}
