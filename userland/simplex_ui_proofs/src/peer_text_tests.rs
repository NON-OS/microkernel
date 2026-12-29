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

//! Text a peer controls: contact and member names, messages, group names,
//! file names and a link's preview. Marks that reorder a line and control
//! characters are gone before the window keeps any of it; a name in one of
//! the window's own notices stands in quotes, cut short, so a peer's words
//! never read as the window's; a megabyte message, broken UTF-8 on the wire
//! and ten thousand messages at once leave the window answering, its
//! history held to its bound.

use std::time::Instant;

use crate::fixture::event;
use crate::history_tests::{here, info, item, opened};
use crate::link::ws_read::{take, Got};
use crate::model::chat::KEEP;
use crate::proto::clean::{quoted, QUOTE_MAX, TEXT_MAX};

/// A string from a peer that carries every mark the window must drop.
const HOSTILE: &str = r#"a\u202eb\u2066c\u200fd\u0007e\u001b[2Jf\u0000g"#;

fn arrive(m: &mut crate::model::state::Model, items: &[String]) {
    let cis: Vec<String> =
        items.iter().map(|it| format!(r#"{{"chatInfo":{},"chatItem":{it}}}"#, info())).collect();
    m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{}]}}"#, cis.join(","))));
}

fn clean_of_marks(s: &str) -> bool {
    !s.chars().any(|c| {
        (c.is_control() && c != '\n')
            || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200f}')
    })
}

#[test]
fn a_peer_name_in_a_notice_stands_in_quotes_and_is_cut() {
    let mut m = opened(1, 3);
    let posing = r#"carol is connected; Files is not open: choose File"#;
    m.apply(event(&format!(
        r#"{{"type":"contactConnected","contact":{{"contactId":9,"profile":{{"displayName":"{posing}"}}}}}}"#
    )));
    assert!(m.notice.starts_with('“') && m.notice.ends_with("” is connected"), "{}", m.notice);
    assert!(m.notice.contains('…'), "a long name is cut: {}", m.notice);
    assert_eq!(quoted("bob"), "“bob”");
    let long = "x".repeat(QUOTE_MAX + 10);
    let q = quoted(&long);
    assert!(q.len() <= QUOTE_MAX + "“”…".len() && q.ends_with("…”"), "{q}");
    assert_eq!(
        quoted(&"ب".repeat(40)).chars().filter(|c| *c == 'ب').count(),
        QUOTE_MAX / 2,
        "cut on a character"
    );
}

#[test]
fn marks_and_control_characters_are_gone_from_every_peer_field() {
    let mut m = opened(1, 3);
    let named = item(40, HOSTILE);
    let file = item(41, "").replace(
        r#""content":"#,
        &format!(r#""file":{{"fileId":41,"fileName":"{HOSTILE}.pdf","fileSize":3,"fileStatus":{{"type":"rcvInvitation"}}}},"content":"#),
    );
    let preview = item(42, "").replace(
        r#"{"type":"text","text":""}"#,
        &format!(r#"{{"type":"link","text":"see {HOSTILE}","preview":{{"uri":"https://x","title":"TITLE-FROM-PEER","description":"DESC-FROM-PEER","image":""}}}}"#),
    );
    arrive(&mut m, &[named, file, preview]);
    let chat = crate::history_tests::open(&m);
    for it in &chat.items {
        assert!(clean_of_marks(&it.text), "{:?}", it.text);
        if let Some(f) = &it.file {
            assert!(clean_of_marks(&f.name) && !f.name.contains('\n'), "{:?}", f.name);
        }
        assert!(
            !it.text.contains("TITLE-FROM-PEER") && !it.text.contains("DESC-FROM-PEER"),
            "a preview's words are not shown"
        );
    }
    let group = format!(
        r#"{{"type":"receivedGroupInvitation","groupInfo":{{"groupId":5,"localDisplayName":"g","groupProfile":{{"displayName":"{HOSTILE}"}},"membership":{{"groupMemberId":1,"memberId":"m1","localDisplayName":"me","memberProfile":{{"displayName":"me"}},"memberStatus":"invited","memberRole":"member"}}}},"contact":{{"contactId":7,"profile":{{"displayName":"{HOSTILE}"}}}}}}"#
    );
    m.apply(event(&group));
    assert!(m.notice.contains("invites you to"), "{:?}", m.notice);
    assert!(clean_of_marks(&m.notice) && !m.notice.contains('\n'), "{:?}", m.notice);
    for c in &m.chats {
        assert!(clean_of_marks(&c.name) && !c.name.contains('\n'), "{:?}", c.name);
    }
}

#[test]
fn a_megabyte_message_is_held_to_its_bound_and_the_window_answers() {
    let mut m = opened(1, 3);
    let big = "ق".repeat(512 * 1024);
    let start = Instant::now();
    arrive(&mut m, &[item(50, &big)]);
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    let kept = &crate::history_tests::open(&m).items.iter().find(|i| i.id == 50).unwrap().text;
    assert!(kept.len() <= TEXT_MAX && kept.chars().all(|c| c == 'ق'), "{}", kept.len());
}

#[test]
fn broken_utf8_on_the_wire_is_no_text_and_the_next_frame_reads() {
    let body: &[u8] = b"{\"resp\":\"\xff\xfe\xc3\"}";
    let mut f = vec![0x81, body.len() as u8];
    f.extend_from_slice(body);
    let good = br#"{"resp":{"type":"cmdOk"}}"#;
    f.extend_from_slice(&[0x81, good.len() as u8]);
    f.extend_from_slice(good);
    assert!(!matches!(take(&mut f), Some(Got::Text(_))), "broken UTF-8 is never text");
    assert_eq!(take(&mut f), Some(Got::Text(String::from_utf8(good.to_vec()).unwrap())));
}

#[test]
fn ten_thousand_messages_at_once_keep_the_history_to_its_bound() {
    let mut m = opened(1, 3);
    let flood: Vec<String> =
        (100..10_100).map(|id| item(id, "spam").replace("rcvRead", "rcvNew")).collect();
    let start = Instant::now();
    arrive(&mut m, &flood);
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    let chat = crate::history_tests::open(&m);
    assert!(chat.items.len() <= KEEP, "{}", chat.items.len());
    assert_eq!(chat.items.last().map(|i| i.id), Some(10_099), "the newest is kept");
    assert_eq!(m.selected, Some(here()), "the open chat stays open");
    (m.focus, m.compose) = (crate::model::focus::Focus::Compose, String::from("still typing"));
    m.on_key(crate::model::focus::Key::Char('!'));
    assert_eq!(m.compose, "still typing!", "the window still takes keys");
}

#[test]
fn a_peer_message_is_never_drawn_as_ones_own() {
    let mut m = opened(1, 3);
    arrive(&mut m, &[item(60, "me: I agree to pay").replace("rcvRead", "rcvNew")]);
    let it = crate::history_tests::open(&m).items.iter().find(|i| i.id == 60).cloned().unwrap();
    assert!(!it.sent, "the core's chatDir says who wrote it, never the text");
    assert_eq!(it.text, "me: I agree to pay");
}
