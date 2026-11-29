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

//! The network's required subprotocols, against the ones the capsule speaks.

use crate::directory::consensus::parse;
use crate::directory::consensus::protocols::{required, Required};
use crate::vectors::CONSENSUS;

/* The two lines of the 2026-11-27 14:00 consensus, as served. */
const REQUIRED_LIVE: &[u8] = b"Cons=2 Desc=2 FlowCtrl=1 Link=4 Microdesc=2 Relay=2";
const RECOMMENDED_LIVE: &[u8] =
    b"Cons=2 Desc=2-4 DirCache=2 FlowCtrl=1-2 HSDir=2 HSIntro=4 HSRend=2 Link=4-5 Microdesc=2-3 Relay=2-6";

#[test]
fn the_live_consensus_requires_nothing_unspoken() {
    let doc = parse(CONSENSUS).expect("the live consensus parses");
    assert_eq!(doc.required, Required::Met);
    assert_eq!(required(REQUIRED_LIVE), Required::Met);
}

/*
 * The recommended line is what the network would require next. It is not met:
 * DirCache (entry 2) is the first thing on it this client does not speak, and
 * FlowCtrl=2 and Relay=4-6 follow. Held here so the day it is promoted is a
 * failing proof, not a surprise.
 */
#[test]
fn the_live_recommendation_is_not_met_and_says_where() {
    assert_eq!(required(RECOMMENDED_LIVE), Required::Unmet(2));
    assert_eq!(required(b"FlowCtrl=1-2"), Required::Unmet(0));
    assert_eq!(required(b"Relay=2-4"), Required::Unmet(0));
    assert_eq!(required(b"Microdesc=2-3 Desc=2-4"), Required::Met);
}

#[test]
fn every_version_in_a_range_is_required() {
    assert_eq!(required(b"Link=4-5"), Required::Met);
    assert_eq!(required(b"Link=3-5"), Required::Unmet(0), "link 3 is not spoken");
    assert_eq!(required(b"Link=4,6"), Required::Unmet(0));
    assert_eq!(required(b"Link=5,4"), Required::Met);
}

#[test]
fn a_subprotocol_never_spoken_is_unmet() {
    assert_eq!(required(b"Conflux=1"), Required::Unmet(0));
    assert_eq!(required(b"Cons=2 Padding=2"), Required::Unmet(1));
    assert_eq!(required(b"Link=4 Unheard=1"), Required::Unmet(1));
    assert_eq!(required(b"link=4"), Required::Unmet(0), "names are case sensitive");
}

#[test]
fn nothing_required_is_met() {
    assert_eq!(required(b""), Required::Met);
    assert_eq!(required(b"Unheard="), Required::Met, "a name with no versions asks for none");
}

#[path = "consensus_protocols_more_tests.rs"]
mod consensus_protocols_more_tests;
