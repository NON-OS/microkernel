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

//! Each install gate reads as a sentence on its row, passing or failing,
//! in one line of the text column of the detail pane, and the bond row says
//! what the market read of the bond, or that it read none yet.

use nonos_market_proto::{BondCode, GATES};
use nonos_toolkit::widgets::text::{truncate, width};

use crate::store::gate_by::By;
use crate::store::gate_words::{bond_said, said, FAILED, PASSED};
use crate::store::ui::metrics::metrics;
use crate::store::verdict::BOND_GATE;

fn words(gate: usize, pass: bool, bond: BondCode) -> &'static str {
    core::str::from_utf8(said(gate, pass, bond, By::Operator)).unwrap()
}

#[test]
fn each_gate_says_what_it_found_passing_and_failing() {
    let pinned: [(&str, &str); 10] = [
        ("The marketplace operator signed the catalogue", "The catalogue signature did not verify"),
        ("It names a package and its hashes", "It names no package to fetch"),
        ("The publisher signed this release", "The publisher signature did not verify"),
        ("The operator validated this release", "The operator has not validated this release"),
        ("It runs on this kind of machine", "It is built for another kind of machine"),
        ("It carries a proof the system accepts", "It carries no proof the system accepts"),
        (
            "It is free, or publisher and payee signed it",
            "Publisher and payee have not both signed it",
        ),
        ("It is free, or the payee attested to it", "The payee has not attested to this release"),
        (
            "It needs no guest policy, or has a valid one",
            "Its guest policy is missing or not valid",
        ),
        ("Its shown price matches what it sells", "Its shown price contradicts what it sells"),
    ];
    assert_eq!(pinned.len() + 1, GATES.len(), "every gate but the bond");
    for (i, (pass, fail)) in pinned.into_iter().enumerate() {
        let u = BondCode::Unread;
        assert_eq!((words(i, true, u), words(i, false, u)), (pass, fail), "gate {i}");
    }
}

#[test]
fn the_bond_row_reads_its_code() {
    let pinned = [
        (BondCode::Unread, false, "The bond of the seller has not been read yet"),
        (BondCode::NotNeeded, true, "It sells nothing that needs a seller bond"),
        (BondCode::Active, true, "The seller holds an active bond"),
        (BondCode::NotThisListing, false, "The bond is for another payee or publisher key"),
        (BondCode::Inactive, false, "The bond of the seller is not active"),
        (BondCode::BelowMinimum, false, "The bond of the seller is too small"),
        (BondCode::PriceAboveBond, false, "Its escrow price is more than the bond covers"),
        (BondCode::NotBought, false, "Not bought yet: buy it in the wallet first"),
        (BondCode::WorkDiffers, false, "Its listing on chain differs from the one shown"),
    ];
    for (code, pass, sentence) in pinned {
        assert_eq!(code.passes(), pass, "{code:?}");
        assert_eq!(words(BOND_GATE, pass, code), sentence, "{code:?}");
    }
}

#[test]
fn every_sentence_is_whole_on_one_gate_row() {
    let m = metrics();
    let room = m.detail_w - m.detail_pad * 2;
    let codes = (0..=u8::MAX).map_while(BondCode::from_byte);
    let all = PASSED.iter().chain(FAILED.iter()).copied().chain(codes.map(bond_said));
    for sentence in all {
        let s = core::str::from_utf8(sentence).unwrap();
        assert!(width(s, m.small_px) <= room, "{s:?} is wider than {room}");
        assert_eq!(truncate(s, room, m.small_px), s, "drawn whole");
        assert!(s.split(' ').count() >= 4, "{s:?} is a sentence, not a mark");
    }
}

#[test]
fn passing_and_failing_never_read_alike() {
    for i in 0..PASSED.len() {
        assert_ne!(PASSED[i], FAILED[i], "gate {i}");
        assert!(FAILED.iter().filter(|f| **f == FAILED[i]).count() == 1, "gate {i}");
    }
    assert!(PASSED.iter().chain(FAILED.iter()).all(|s| !s.contains(&b'\'')), "no apostrophe");
}
