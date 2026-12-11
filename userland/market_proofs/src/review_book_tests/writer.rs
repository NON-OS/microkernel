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

//! A review written here: signed by the review key of this machine, naming
//! the release installed, with a receipt only this key makes for this app
//! and release; refused with no clock, and on every field a reader refuses.

use nonos_review::{read, Refused};

use super::fixture::key;
use crate::reviews_writer::{receipt, time_after, written, NotWritten};

const PKG: [u8; 32] = [7; 32];

#[test]
fn a_review_written_here_reads_back_as_written() {
    let kp = key(1);
    let b = written(&kp, (b"community.notes", PKG), 4, "Fast.\nLocal.".as_bytes(), 1_796_990_000);
    let r = read(&b.expect("written")).expect("a review");
    assert_eq!((r.stars, r.release, r.key), (4, PKG, kp.public));
    assert_eq!((r.written_at, &r.text[..]), (1_796_990_000, "Fast.\nLocal."));
    assert_eq!(r.receipt, receipt(&kp.private, b"community.notes", &PKG));
}

#[test]
fn no_one_makes_the_receipt_from_what_a_review_shows() {
    let kp = key(1);
    let b = written(&kp, (b"community.notes", PKG), 4, b"ok", 1_796_990_000).expect("written");
    let r = read(&b).expect("a review");
    for public in [r.key, r.release, r.receipt] {
        assert_ne!(r.receipt, receipt(&public, b"community.notes", &PKG), "{public:?}");
    }
}

#[test]
fn a_review_replacing_one_is_written_later_than_it() {
    assert_eq!(time_after(500, None), 500);
    assert_eq!(time_after(500, Some(400)), 500);
    assert_eq!(time_after(500, Some(500)), 501, "the same second");
    assert_eq!(time_after(500, Some(900)), 901, "a clock stepped back");
    assert_eq!(time_after(500, Some(u64::MAX)), u64::MAX, "no wrap; the reader refuses it");
}

#[test]
fn the_receipt_names_the_machine_the_app_and_the_release() {
    let (a, b) = (key(1).private, key(2).private);
    let base = receipt(&a, b"community.notes", &PKG);
    assert_ne!(base, receipt(&b, b"community.notes", &PKG), "another machine");
    assert_ne!(base, receipt(&a, b"community.other", &PKG), "another app");
    assert_ne!(base, receipt(&a, b"community.notes", &[8; 32]), "another release");
    assert_ne!(receipt(&a, b"ab", &PKG), receipt(&a, b"a", &[b'b'; 32]), "lengths kept apart");
    assert_eq!(base, receipt(&a, b"community.notes", &PKG));
}

#[test]
fn no_review_is_written_without_a_clock_or_with_a_field_a_reader_refuses() {
    let kp = key(1);
    let at = |listing: &[u8], package, stars, text: &[u8], now| {
        written(&kp, (listing, package), stars, text, now).err()
    };
    assert_eq!(at(b"community.notes", PKG, 4, b"ok", 0), Some(NotWritten::NoClock));
    let refused = |r| Some(NotWritten::Refused(r));
    assert_eq!(at(b"community.notes", PKG, 0, b"ok", 9), refused(Refused::Stars));
    assert_eq!(at(b"community.notes", PKG, 6, b"ok", 9), refused(Refused::Stars));
    assert_eq!(at(b"community.notes", [0; 32], 4, b"ok", 9), refused(Refused::Release));
    assert_eq!(at(b"Community", PKG, 4, b"ok", 9), refused(Refused::Listing));
    assert_eq!(at(b"community.notes", PKG, 4, &[0xff, 0xfe], 9), refused(Refused::Text));
    assert_eq!(at(b"community.notes", PKG, 4, "x\u{202E}y".as_bytes(), 9), refused(Refused::Text));
}
