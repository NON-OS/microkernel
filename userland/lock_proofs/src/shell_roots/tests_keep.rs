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

//! The write: bounds before anything is touched, nothing on a boot that
//! keeps nothing, the copy the store loaded let go before the write, and a
//! persist only after a whole write.

use nonos_lock::roots_wire::ROOTS_MAX;

use super::fake::{clean, Fake};
use super::keep::{keep, Fail};
use super::seen::Guard;

/// A write after a hand-over of no file, as `clean` shows none.
fn kept(mut fake: Fake, bytes: &[u8]) -> (Result<(), Fail>, Vec<&'static str>) {
    let out = keep(&mut fake, &mut Guard::default(), bytes, ROOTS_MAX);
    (out, fake.asked)
}

#[test]
fn a_list_is_written_whole_then_persisted_under_its_one_name() {
    let (out, asked) = kept(clean(), &[7; 1021]);
    assert_eq!(out, Ok(()));
    assert_eq!(asked, ["dirs", "unlink", "write", "persist"]);
}

#[test]
fn bytes_out_of_bounds_touch_nothing() {
    for bytes in [vec![], vec![0u8; ROOTS_MAX + 1]] {
        let (out, asked) = kept(clean(), &bytes);
        assert_eq!(out, Err(Fail::Bounds), "{} bytes", bytes.len());
        assert!(asked.is_empty(), "{} bytes reached the store", bytes.len());
    }
    assert_eq!(kept(clean(), &vec![0u8; ROOTS_MAX]).0, Ok(()), "the bound itself");
}

#[test]
fn a_boot_that_keeps_nothing_touches_nothing() {
    let (out, asked) = kept(Fake { keeping: false, ..clean() }, &[7; 1021]);
    assert_eq!(out, Err(Fail::Amnesic));
    assert!(asked.is_empty(), "the loaded copy was let go on a boot that keeps nothing");
}

#[test]
fn a_failed_write_is_not_persisted_and_a_failed_persist_is_reported() {
    let (out, asked) = kept(Fake { write_ok: false, ..clean() }, &[7; 1021]);
    assert_eq!(out, Err(Fail::Write));
    assert!(!asked.contains(&"persist"), "a partial file was persisted");
    let (out, _) = kept(Fake { persist_ok: false, ..clean() }, &[7; 1021]);
    assert_eq!(out, Err(Fail::Persist));
}
