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

//! A field no reader keeps is refused when signed here and, signed by hand
//! with the checks skipped, again when read; and every refusal has words.

use crate::support::{forged, key, review};
use nonos_review::{read, sign, Refused, Review, WRITTEN_BEFORE};

/// A change to a valid review that no reader keeps.
type Bend = fn(&mut Review);

const BENT: [(Bend, Refused); 11] = [
    (|r| r.stars = 0, Refused::Stars),
    (|r| r.stars = 6, Refused::Stars),
    (|r| r.release = [0; 32], Refused::Release),
    (|r| r.written_at = 0, Refused::Time),
    (|r| r.written_at = WRITTEN_BEFORE, Refused::Time),
    (|r| r.written_at = u64::MAX, Refused::Time),
    (|r| r.listing = Vec::new(), Refused::Listing),
    (|r| r.listing = b"Community.Notes".to_vec(), Refused::Listing),
    (|r| r.listing = vec![b'a'; 129], Refused::Listing),
    (|r| r.text = "fine \u{202E}enif".into(), Refused::Text),
    (|r| r.text = "w".repeat(1025), Refused::Text),
];

#[test]
fn a_bent_field_is_not_signed_here() {
    let kp = key(1);
    for (bend, why) in BENT {
        let mut r = review(&kp);
        bend(&mut r);
        assert_eq!(sign(&r, &kp), Err(why), "{r:?}");
    }
}

#[test]
fn a_bent_field_signed_by_hand_is_refused_when_read() {
    let kp = key(1);
    assert_eq!(read(&forged(&review(&kp), &kp)), Ok(review(&kp)), "the hand layout is NRV1");
    for (bend, why) in BENT {
        let mut r = review(&kp);
        bend(&mut r);
        assert_eq!(read(&forged(&r, &kp)), Err(why), "{r:?}");
    }
}

#[test]
fn the_last_second_before_2100_is_kept() {
    let kp = key(1);
    let mut r = review(&kp);
    r.written_at = WRITTEN_BEFORE - 1;
    assert_eq!(read(&sign(&r, &kp).expect("signs")), Ok(r));
}

#[test]
fn every_refusal_is_said_in_words() {
    let all = [
        Refused::Length,
        Refused::Magic,
        Refused::Version,
        Refused::Reserved,
        Refused::Stars,
        Refused::Release,
        Refused::Time,
        Refused::Listing,
        Refused::Text,
        Refused::Signature,
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(a.said().ends_with("was not kept."), "{a:?}");
        assert!(all[i + 1..].iter().all(|b| a.said() != b.said()), "{a:?} reads as its own");
    }
}
