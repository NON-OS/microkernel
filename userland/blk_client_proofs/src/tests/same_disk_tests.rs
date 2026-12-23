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

//! The check an install makes of its disk before the first write: the
//! part the driver names now against the row the person chose.

use crate::error::BlkError;
use crate::identity_parse::Identity;
use crate::no_name::unnamed;
use crate::same_disk::{identity_now, same_disk, same_part, scanned_print, Answer, NoPrint, Seen};

fn part(serial: u8) -> Identity {
    Identity { model: [b'M'; 40], serial: [serial; 20], emmc: false }
}

fn row(identity: Option<Identity>) -> Seen<Identity> {
    Seen { sectors: 1 << 24, block: 512, identity }
}

#[test]
fn the_same_part_is_the_disk_chosen() {
    let r = row(Some(part(b'A')));
    assert!(same_disk(&r, Some(&r)));
    assert!(same_disk(&row(None), Some(&row(None))), "a part with no name, by its sizes");
}

#[test]
fn another_part_or_no_answer_is_not() {
    let r = row(Some(part(b'A')));
    assert!(!same_disk(&r, Some(&row(Some(part(b'B'))))), "another serial");
    assert!(!same_disk(&r, Some(&row(None))), "a name gone");
    assert!(!same_disk(&r, None), "no part");
    let bigger = Seen { sectors: r.sectors + 8, ..r };
    assert!(!same_disk(&r, Some(&bigger)), "another size");
    let blocks = Seen { block: 4096, ..r };
    assert!(!same_disk(&r, Some(&blocks)), "another block size");
    assert!(!same_disk(&row(None), Some(&Seen { sectors: 8, ..row(None) })));
}

#[test]
fn a_scan_offers_a_disk_only_by_a_print_that_held() {
    assert_eq!(scanned_print(Some([1; 32]), Some([1; 32])), Ok([1; 32]));
    assert_eq!(scanned_print(Some([1; 32]), Some([2; 32])), Err(NoPrint::Changed));
    assert_eq!(scanned_print(None, Some([1; 32])), Err(NoPrint::Unread));
    assert_eq!(scanned_print(Some([1; 32]), None), Err(NoPrint::Unread));
    assert_eq!(scanned_print(None, None), Err(NoPrint::Unread));
}

#[test]
fn a_driver_that_does_not_answer_is_no_other_part() {
    let r = row(Some(part(b'A')));
    assert_eq!(same_part(&r, Answer::Silent(-110)), Err(-110), "its status");
    assert_eq!(same_part(&r, Answer::Gone), Ok(false));
    assert_eq!(same_part(&r, Answer::Part(r)), Ok(true));
    assert_eq!(same_part(&r, Answer::Part(row(Some(part(b'B'))))), Ok(false));
}

#[test]
fn an_identify_refused_is_no_name_only_where_it_means_none() {
    assert_eq!(unnamed::<Identity>(BlkError::Status(-19)), Ok(None), "ENODEV");
    assert_eq!(unnamed::<Identity>(BlkError::Status(-22)), Ok(None), "an op not known");
    assert_eq!(unnamed::<Identity>(BlkError::Status(-110)), Err(BlkError::Status(-110)));
    assert_eq!(unnamed::<Identity>(BlkError::BadLength), Err(BlkError::BadLength));
    let named = row(Some(part(b'A')));
    assert_eq!(identity_now(&named, Err::<Option<Identity>, i32>(-5)), Err(-5));
    assert_eq!(identity_now(&row(None), Err::<Option<Identity>, i32>(-5)), Ok(None), "sizes alone");
    assert_eq!(identity_now(&named, Ok::<_, i32>(Some(part(b'A')))), Ok(Some(part(b'A'))));
}
