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

//! An app imported from another machine: the record the Terminal checked
//! is asked of the kernel only for the listing shown, vouched for here,
//! naming that measurement under that developer key; each kernel answer
//! to the ask and to its collection says what follows.

use nonos_market_proto::Release;
use nonos_terminal_start::{record, Enrol, TRAILER_LEN};

use super::fixture::{described, listing};
use crate::store::listing::Listing;
use crate::store::release_start::{after_apply, after_ask, bound, EnrolSaid, Next};

const KEY: [u8; 32] = [0xA7; 32];
const PACKAGE: [u8; 32] = [0x5a; 32];

fn checked(package: [u8; 32], publisher: [u8; 32]) -> Enrol {
    Enrol { publisher, record: record(&package, 0x3d, &[7; TRAILER_LEN]).unwrap() }
}

fn shown(vouched: bool) -> Listing {
    let mut l = described(listing(b"community.notes", b"Notes"), b"a first app");
    if let Some(d) = l.known.detail.as_mut() {
        d.publisher_key = KEY;
    }
    let release = Release {
        version: b"notes".to_vec(),
        note: Vec::new(),
        package: PACKAGE,
        proof_anchors: Vec::new(),
    };
    l.known.release = Some(release);
    l.known.vouched = vouched;
    l
}

#[test]
fn only_the_release_shown_under_the_key_trusted_is_asked() {
    assert!(bound(&shown(true), &checked(PACKAGE, KEY)));
    assert!(!bound(&shown(false), &checked(PACKAGE, KEY)), "a key not trusted here");
    assert!(!bound(&shown(true), &checked([0x5b; 32], KEY)), "another package");
    assert!(!bound(&shown(true), &checked(PACKAGE, [0xA8; 32])), "another developer key");
    let mut unread = shown(true);
    unread.known.release = None;
    assert!(!bound(&unread, &checked(PACKAGE, KEY)), "a release not yet read");
    let mut undescribed = shown(true);
    undescribed.known.detail = None;
    assert!(!bound(&undescribed, &checked(PACKAGE, KEY)), "a key not yet read");
}

#[test]
fn each_answer_to_the_ask_says_what_follows() {
    assert_eq!(after_ask(9), Next::Wait(9));
    assert_eq!(after_ask(0), Next::Wait(0));
    assert_eq!(after_ask(-17), Next::Enrolled, "a root enrolled already starts at once");
    assert_eq!(after_ask(-11), Next::Said(EnrolSaid::RootsNotBack));
    assert_eq!(after_ask(-1), Next::Said(EnrolSaid::Ceiling));
    assert_eq!(after_ask(-16), Next::Said(EnrolSaid::Full));
    assert_eq!(after_ask(-22), Next::Said(EnrolSaid::Refused(-22)), "a trailer that does not fold");
}

#[test]
fn the_strip_is_waited_on_until_the_person_answers() {
    assert_eq!(after_apply(-115, 9), Next::Wait(9));
    assert_eq!(after_apply(-11, 9), Next::Wait(9));
    assert_eq!(after_apply(1, 9), Next::Enrolled);
    assert_eq!(after_apply(0, 9), Next::Enrolled, "enrolled for this boot, not sealed");
    assert_eq!(after_apply(-13, 9), Next::Said(EnrolSaid::Declined));
    assert_eq!(after_apply(-116, 9), Next::Said(EnrolSaid::Stale));
    assert_eq!(after_apply(-2, 9), Next::Said(EnrolSaid::Refused(-2)));
}

#[test]
fn each_enrol_answer_reads_as_its_own_short_sentence() {
    let all = [
        EnrolSaid::OnStrip,
        EnrolSaid::OtherRelease,
        EnrolSaid::RootsNotBack,
        EnrolSaid::Declined,
        EnrolSaid::Stale,
        EnrolSaid::Full,
        EnrolSaid::Ceiling,
        EnrolSaid::Refused(-5),
    ];
    let mut words: Vec<&str> =
        all.iter().map(|s| core::str::from_utf8(s.label()).unwrap()).collect();
    for s in &words {
        assert!(s.len() <= 60 && !s.contains('\''), "{s:?}");
    }
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), all.len(), "no two answers read alike");
}
