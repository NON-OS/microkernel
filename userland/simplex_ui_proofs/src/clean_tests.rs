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

//! What comes off the network is held before the window keeps it: a name
//! loses control characters and line breaks and is cut at NAME_MAX, a
//! message keeps its lines and is cut at TEXT_MAX, the marks that reorder a
//! line go from both, the joiners Persian and joined emoji are written with
//! stay in a message and go from a name, and a link with anything but visible ASCII, or longer
//! than LINK_MAX, is no link.

use crate::proto::clean::{self, LINK_MAX, NAME_MAX, TEXT_MAX, WORDS_MAX};
use crate::proto::envelope::incoming;
use crate::proto::resp::Resp;

#[test]
fn a_name_is_one_clean_line_cut_at_its_limit() {
    assert_eq!(clean::name("al\u{1b}[31mice\nbob\tc"), "al[31micebob c");
    assert_eq!(clean::name("ad\u{202E}nimda"), "adnimda", "a right-to-left override goes");
    assert_eq!(clean::name("a\u{200B}b"), "ab", "a zero-width mark goes");
    let long = "é".repeat(NAME_MAX);
    let cut = clean::name(&long);
    assert!(cut.len() <= NAME_MAX && cut.chars().all(|c| c == 'é'), "cut on a boundary");
}

#[test]
fn a_message_keeps_its_lines_and_is_cut_at_its_limit() {
    assert_eq!(clean::text("one\ntwo\r\n\u{7}three"), "one\ntwo\nthree");
    assert_eq!(clean::text(&"x".repeat(TEXT_MAX + 10)).len(), TEXT_MAX);
    assert_eq!(clean::words(&"e".repeat(WORDS_MAX * 2)).len(), WORDS_MAX);
}

#[test]
fn a_link_is_visible_ascii_within_its_limit_or_none() {
    let ok = "https://smp4.simplex.im/i#abc";
    assert_eq!(clean::link(ok).as_deref(), Some(ok));
    assert_eq!(clean::link("https://a b"), None, "a space");
    assert_eq!(clean::link("https://a\u{202E}b"), None, "a reordering mark");
    assert_eq!(clean::link("simplex:/\n"), None, "a line break");
    assert_eq!(clean::link(""), None);
    assert_eq!(clean::link(&"a".repeat(LINK_MAX + 1)), None, "too long");
    assert!(clean::link(&"a".repeat(LINK_MAX)).is_some());
}

#[test]
fn names_texts_and_links_from_the_core_arrive_clean() {
    let req = r#"{"resp":{"type":"receivedContactRequest","contactRequest":{"contactRequestId":4,"profile":{"displayName":"ev\u001b]0;x\u0007e"}}}}"#;
    assert_eq!(incoming(req).unwrap().resp, Resp::Request { id: 4, name: "ev]0;xe".into() });
    let bad = r#"{"resp":{"type":"invitation","connReqInvitation":"https://x/i#a b"}}"#;
    assert_eq!(incoming(bad), None, "an invitation whose link is no link is not read");
    let long = "y".repeat(TEXT_MAX * 2);
    let item = format!(
        r#"{{"resp":{{"type":"newChatItems","chatItems":[{{"chatInfo":{{"type":"direct","contact":{{"contactId":2,"profile":{{"displayName":"n\u0008"}}}}}},"chatItem":{{"chatDir":{{"type":"directRcv"}},"meta":{{"itemId":9,"itemTs":"2026-12-28T10:00:00Z","itemStatus":{{"type":"rcvNew"}}}},"content":{{"msgContent":{{"type":"text","text":"{long}"}}}}}}}}]}}}}"#
    );
    let Resp::NewItems(items) = incoming(&item).unwrap().resp else { panic!() };
    assert_eq!(items[0].name, "n");
    assert_eq!(items[0].item.text.len(), TEXT_MAX);
}

#[test]
fn a_message_keeps_its_joiners_and_a_name_does_not() {
    let persian = "می\u{200C}خواهم";
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    assert_eq!(clean::text(persian), persian, "the non-joiner Persian writes with");
    assert_eq!(clean::text(family), family, "the joiner of a joined emoji");
    assert_eq!(clean::name(persian), "میخواهم");
    assert_eq!(clean::name("ali\u{200D}ce"), "alice");
    assert_eq!(clean::words("a\u{200C}b"), "ab");
    assert_eq!(clean::text("a\u{200B}b\u{200E}c\u{202E}d"), "abcd", "the other marks still go");
}
