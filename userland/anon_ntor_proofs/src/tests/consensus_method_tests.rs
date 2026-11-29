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

//! The consensus method floor: below 37, families may be on a line this
//! client does not read.

use crate::directory::consensus::{admit, parse, Admission, Speakable, MIN_METHOD};
use crate::vectors::CONSENSUS;

fn with(from: &str, to: &str) -> alloc::string::String {
    let text = core::str::from_utf8(CONSENSUS).expect("text");
    let changed = text.replacen(from, to, 1);
    assert_ne!(changed, text, "{from} was found");
    changed
}

#[test]
fn the_live_consensus_is_speakable() {
    let doc = parse(CONSENSUS).expect("parses");
    assert_eq!(doc.method, 38, "consensus-method 38");
    assert_eq!(doc.speakable(), Speakable::Yes);
    assert_eq!(MIN_METHOD, 37, "the first method with family-ids only");
}

/*
 * Below method 37 a relay's family may be on the obsolete `family` line, which
 * this client does not read; such a consensus is refused, not used without
 * families. A document with no method line at all is refused the same way.
 */
#[test]
fn a_consensus_below_the_family_ids_method_is_refused() {
    let old = with("consensus-method 38\n", "consensus-method 36\n");
    assert_eq!(parse(old.as_bytes()).expect("parses").speakable(), Speakable::OldMethod);
    let floor = with("consensus-method 38\n", "consensus-method 37\n");
    assert_eq!(parse(floor.as_bytes()).expect("parses").speakable(), Speakable::Yes);
    let none = with("consensus-method 38\n", "");
    assert_eq!(parse(none.as_bytes()).expect("parses").speakable(), Speakable::OldMethod);
}

/*
 * The order a fetched consensus is judged in: signatures, window, then what
 * it requires. Here one that requires a newer client (FlowCtrl=2).
 */
#[test]
fn admission_is_signatures_then_window_then_protocols() {
    let raised = with("FlowCtrl=1 Link=4", "FlowCtrl=1-2 Link=4");
    let doc = parse(raised.as_bytes()).expect("parses");
    let inside = doc.valid_after + 60;
    assert_eq!(admit(&doc, false, inside), Admission::Unsigned, "unsigned never says outdated");
    assert_eq!(
        admit(&doc, true, doc.valid_until),
        Admission::Expired,
        "expired is stale, not outdated"
    );
    assert_eq!(admit(&doc, true, doc.valid_after - 1), Admission::Expired);
    assert_eq!(admit(&doc, true, inside), Admission::Unspeakable(Speakable::Unmet(2)));
    let live = parse(CONSENSUS).expect("parses");
    assert_eq!(admit(&live, true, inside), Admission::Admitted);
    assert_eq!(admit(&live, false, inside), Admission::Unsigned);
}
