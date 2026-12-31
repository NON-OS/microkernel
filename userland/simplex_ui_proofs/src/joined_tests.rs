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

//! Whose chat is open once a contact connects. The core lists a contact of
//! its own from the first start, so a chat is always open by then: the one
//! the person waited for opens in its place, and words already on the line
//! never change who they go to. A letter typed while a link stands over the
//! open chat goes nowhere.

use crate::fixture::{event, recorded};
use crate::key_tests::type_text;
use crate::model::focus::{Focus, Key};
use crate::model::panel::PanelKind;
use crate::model::state::Model;
use crate::proto::chat_ref::{ChatKind, ChatRef};
use crate::proto::cmd::Cmd;
use crate::proto::envelope::Incoming;

const TEAM: ChatRef = ChatRef { kind: ChatKind::Direct, id: 2 };
const CAROL: ChatRef = ChatRef { kind: ChatKind::Direct, id: 9 };
const LINK: &str = "https://smp4.simplex.im/i#key";

/// The window as a first start leaves it: the core's own contact, open.
fn first_start() -> Model {
    let mut m = Model::new();
    m.apply(event(
        r#"{"type":"apiChats","chats":[{"chatInfo":{"type":"direct","contact":{"contactId":2,"localDisplayName":"Ask SimpleX Team","profile":{"displayName":"Ask SimpleX Team"}}},"chatItems":[],"chatStats":{"unreadCount":0}}]}"#,
    ));
    assert_eq!(m.selected, Some(TEAM));
    m.outbox.clear();
    m
}

fn connects(m: &mut Model) {
    m.apply(event(
        r#"{"type":"contactConnected","contact":{"contactId":9,"profile":{"displayName":"carol"}}}"#,
    ));
}

fn invited() -> Model {
    let mut m = first_start();
    m.on_key(Key::Invite);
    assert!(m.apply(Incoming { corr: None, resp: recorded("/_connect 1") }));
    assert_eq!(m.panel.as_ref().map(|p| p.kind), Some(PanelKind::Invitation));
    m
}

fn joining() -> Model {
    let mut m = first_start();
    m.on_key(Key::Connect);
    type_text(&mut m, LINK);
    assert!(m.on_key(Key::Enter));
    m
}

fn first_words_go_to_carol(m: &mut Model) {
    assert_eq!((m.selected, &m.panel), (Some(CAROL), &None));
    m.outbox.clear();
    type_text(m, "hello");
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.outbox, [Cmd::Send(CAROL, "hello".into())]);
}

#[test]
fn the_link_shown_gives_way_to_the_chat_of_who_used_it() {
    let mut m = invited();
    connects(&mut m);
    first_words_go_to_carol(&mut m);
}

#[test]
fn a_link_given_opens_the_chat_it_leads_to() {
    let mut m = joining();
    connects(&mut m);
    first_words_go_to_carol(&mut m);
}

#[test]
fn a_contact_no_one_waits_for_leaves_the_open_chat() {
    let mut m = first_start();
    connects(&mut m);
    assert_eq!(m.selected, Some(TEAM));
    let mut m = joining();
    connects(&mut m);
    m.apply(event(
        r#"{"type":"contactConnected","contact":{"contactId":10,"profile":{"displayName":"dave"}}}"#,
    ));
    assert_eq!(m.selected, Some(CAROL), "a link opens one chat");
}

/// Every key, and a chat pressed in the list, ends the wait: whoever writes
/// to someone else is not moved to another chat under the next letter.
#[test]
fn a_person_gone_on_to_something_else_is_not_moved() {
    let mut m = joining();
    type_text(&mut m, "hey");
    connects(&mut m);
    assert_eq!((m.selected, m.compose.as_str()), (Some(TEAM), "hey"));
    let mut m = joining();
    m.on_key(Key::Tab);
    connects(&mut m);
    assert_eq!(m.selected, Some(TEAM), "the line of the open chat was taken up");
    let mut m = joining();
    assert!(m.open_at(0));
    connects(&mut m);
    assert_eq!(m.selected, Some(TEAM), "a chat was pressed");
}

/// Words written before the link was asked for stay with their chat; the
/// link, used now, is closed all the same.
#[test]
fn words_on_the_line_stay_with_their_chat() {
    let mut m = first_start();
    type_text(&mut m, "half a tho");
    m.on_key(Key::Invite);
    m.apply(Incoming { corr: None, resp: recorded("/_connect 1") });
    connects(&mut m);
    assert_eq!((m.selected, &m.panel), (Some(TEAM), &None));
    assert_eq!(m.compose, "half a tho");
}

#[test]
fn a_link_over_the_open_chat_takes_no_letter_for_it() {
    for compose in [false, true] {
        let mut m = invited();
        if compose {
            m.focus = Focus::Compose;
        }
        m.outbox.clear();
        for key in [Key::Char('h'), Key::Enter, Key::Tab, Key::Backspace, Key::Delete, Key::Timer] {
            assert!(!m.on_key(key), "{key:?}");
        }
        assert!(m.compose.is_empty() && m.outbox.is_empty() && m.confirm.is_none());
        assert!(m.on_key(Key::Esc));
        type_text(&mut m, "h");
        assert_eq!(m.compose, "h", "closed, the chat takes letters again");
    }
}

/// The address stays while people connect through it: it is not used up.
#[test]
fn the_address_shown_stays_when_a_contact_connects() {
    let mut m = first_start();
    m.on_key(Key::Address);
    m.apply(Incoming { corr: None, resp: recorded("/_address 1") });
    connects(&mut m);
    assert_eq!(m.panel.as_ref().map(|p| p.kind), Some(PanelKind::Address));
    assert_eq!(m.selected, Some(TEAM));
}

/// A chat picked in the list is the one seen: a link shown gives way to it.
#[test]
fn a_chat_picked_while_a_link_shows_is_seen() {
    let mut m = invited();
    m.chats.push(crate::model::chat::Chat::new(CAROL, "carol".into()));
    assert!(m.on_key(Key::Down));
    assert_eq!((m.selected, &m.panel), (Some(CAROL), &None));
}

fn line_of(kind: &str, dir: &str, text: &str) -> String {
    format!(
        r#"{{"type":"newChatItems","chatItems":[{{"chatInfo":{{"type":"direct","contact":{{"contactId":9,"localDisplayName":"carol","profile":{{"displayName":"carol"}}}}}},"chatItem":{{"chatDir":{{"type":"{dir}"}},"meta":{{"itemId":{},"itemTs":"2026-12-31T09:58:00Z","itemText":"{text}","itemStatus":{{"type":"rcvRead"}}}},"content":{{"type":"{kind}"}}}}}}]}}"#,
        kind.len()
    )
}

/// The lines a chat opens with are the chat's own: none reads as written by
/// the person, none counts as a message, and the heading says nothing.
#[test]
fn a_chats_own_lines_are_no_messages() {
    let mut m = first_start();
    connects(&mut m);
    m.serial.clear();
    m.apply(event(&line_of("chatBanner", "directSnd", "chat banner")));
    let carol = m.find(CAROL).unwrap();
    assert_eq!(m.chats[carol].preview(), "no messages yet");
    m.apply(event(&line_of("sndChatFeature", "directSnd", "Voice messages: enabled")));
    m.apply(event(&line_of("rcvChatFeature", "directRcv", "Calls: enabled")));
    let carol = m.find(CAROL).unwrap();
    assert_eq!(m.chats[carol].items.len(), 1, "one id here, the later line in its place");
    assert_eq!(m.chats[carol].preview(), "Calls: enabled");
    assert!(m.serial.is_empty(), "{:?}", m.serial);
    m.apply(event(&line_of("sndChatFeature", "directSnd", "Voice messages: enabled")));
    let carol = m.find(CAROL).unwrap();
    assert_eq!(m.chats[carol].preview(), "Voice messages: enabled", "not said by the person");
}
