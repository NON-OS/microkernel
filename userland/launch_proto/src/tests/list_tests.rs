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

//! A list written is read back as it was; unchanged only for the generation asked with.

use super::*;

#[test]
fn a_list_reads_back_as_written() {
    let all = [CALC, TERM, VIEWER, GREX, AGE];
    let b = list(7, &all);
    let r = read_list_reply(&b, None).unwrap();
    assert_eq!(r.generation, 7);
    assert!(!r.unchanged());
    assert_eq!(r.entries().collect::<Vec<_>>(), all);
}

#[test]
fn an_empty_list_is_a_list() {
    let b = list(1, &[]);
    assert_eq!(b, [1, 0, 0, 0, 0, 0]);
    assert_eq!(read_list_reply(&b, None).unwrap().entries().count(), 0);
}

#[test]
fn unchanged_is_only_for_the_generation_asked_with() {
    let mut b = [0u8; 6];
    assert_eq!(write_unchanged(&mut b, 9), Ok(6));
    let r = read_list_reply(&b, Some(9)).unwrap();
    assert!(r.unchanged() && r.generation == 9 && r.entries().count() == 0);
    assert_eq!(read_list_reply(&b, None).unwrap_err(), WireError::Count, "asked with none");
    assert_eq!(read_list_reply(&b, Some(8)).unwrap_err(), WireError::Count, "another one");
    let mut long = b.to_vec();
    long.push(0);
    assert_eq!(read_list_reply(&long, Some(9)).unwrap_err(), WireError::Trailing);
}

#[test]
fn a_generation_is_never_zero() {
    assert_eq!(next_generation(0), 1);
    assert_eq!(next_generation(u32::MAX), 1);
    assert_eq!(next_generation(5), 6);
    assert_eq!(read_list_request(&[0, 0, 0, 0]), Err(WireError::Generation));
    assert_eq!(read_list_reply(&[0, 0, 0, 0, 0, 0], None).unwrap_err(), WireError::Generation);
    assert!(ListWriter::new(&mut [0u8; 16], 0).is_err());
    assert!(write_unchanged(&mut [0u8; 6], 0).is_err());
}

#[test]
fn a_list_request_is_empty_or_one_generation() {
    assert_eq!(read_list_request(&[]), Ok(None));
    assert_eq!(read_list_request(&3u32.to_le_bytes()), Ok(Some(3)));
    assert_eq!(read_list_request(&[1, 0]), Err(WireError::Short));
    assert_eq!(read_list_request(&[1, 0, 0, 0, 0]), Err(WireError::Trailing));
}
