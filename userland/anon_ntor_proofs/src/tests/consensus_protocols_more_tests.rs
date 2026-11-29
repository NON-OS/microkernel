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

//! Versions past the table, malformed lines, and whole documents that ask for more.

use crate::directory::consensus::protocols::{required, Required};
use crate::directory::consensus::{parse, Speakable};
use crate::vectors::CONSENSUS;

#[test]
fn versions_past_the_table_are_unmet_not_dropped() {
    assert_eq!(required(b"Link=63"), Required::Unmet(0));
    assert_eq!(required(b"Link=4-99"), Required::Unmet(0));
    assert_eq!(required(b"Link=4294967295"), Required::Unmet(0));
}

#[test]
fn a_malformed_line_is_never_read_as_met() {
    for line in [
        &b"Link"[..],
        b"=4",
        b"Link=5-4",
        b"Link=a",
        b"Link=4,",
        b"Link=-4",
        b"Link=4-",
        b"Link=4294967296",
        b"Link=18446744073709551616",
    ] {
        assert_eq!(required(line), Required::Malformed, "{}", String::from_utf8_lossy(line));
    }
}

#[test]
fn a_document_requiring_more_is_parsed_as_unmet() {
    let text = core::str::from_utf8(CONSENSUS).expect("text");
    let raised = text.replacen(
        "required-client-protocols Cons=2 Desc=2 FlowCtrl=1 Link=4",
        "required-client-protocols Cons=2 Desc=2 FlowCtrl=1-2 Link=4",
        1,
    );
    assert_ne!(raised, text, "the line was found and raised");
    let doc = parse(raised.as_bytes()).expect("still parses");
    assert_eq!(doc.required, Required::Unmet(2));
}

fn with(from: &str, to: &str) -> alloc::string::String {
    let text = core::str::from_utf8(CONSENSUS).expect("text");
    let changed = text.replacen(from, to, 1);
    assert_ne!(changed, text, "{from} was found");
    changed
}

#[test]
fn a_consensus_requiring_more_or_garbled_is_refused() {
    let more = with("FlowCtrl=1 Link=4", "FlowCtrl=1-2 Link=4");
    assert_eq!(parse(more.as_bytes()).expect("parses").speakable(), Speakable::Unmet(2));
    let garbled = with("FlowCtrl=1 Link=4", "FlowCtrl Link=4");
    assert_eq!(parse(garbled.as_bytes()).expect("parses").speakable(), Speakable::Malformed);
}
