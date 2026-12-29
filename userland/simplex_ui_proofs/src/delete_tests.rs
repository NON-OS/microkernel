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

//! Deleting and disappearing. With the compose line empty, Up and Down pick
//! a message; Delete asks, and Enter deletes a sent one for everyone, M here
//! only, and a received one here only; Esc keeps it, and no other key goes
//! anywhere while it asks. Delete in the list deletes the contact and its
//! chat. What the core deletes, asked or not, leaves the window, a message
//! deleted for everyone keeping only a mark. Ctrl+T sets the contact's
//! disappearing time, and messages sent then carry it. Names in what the
//! core says are held as every string from outside is.

use crate::fixture::event;
use crate::history_tests::{chat, here, ids, info, item, open, opened, page, CONTACT};
use crate::model::delete::{timer_words, Confirm};
use crate::model::focus::{Focus, Key};
use crate::model::state::Model;
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::{Cmd, Everyone};
use crate::proto::item::DELETED;

fn sent(id: i64) -> String {
    item(id, "mine").replace("directRcv", "directSnd").replace("rcvRead", "sndSent")
}

/// The open chat with received 991..=999 and a sent 1000, the compose line
/// focused and empty.
fn composing() -> Model {
    let mut m = opened(991, 999);
    page(&mut m, &[sent(1000)]);
    (m.focus, m.compose) = (Focus::Compose, String::new());
    m.outbox.clear();
    m
}

#[test]
fn up_and_down_pick_a_message_with_the_compose_line_empty() {
    let mut m = composing();
    assert!(m.on_key(Key::Up));
    assert_eq!(m.picked, Some(1000));
    m.on_key(Key::Up);
    assert_eq!(m.picked, Some(999));
    m.on_key(Key::Down);
    m.on_key(Key::Down);
    assert_eq!(m.picked, None, "past the newest, none");
    m.compose = String::from("hi");
    assert!(!m.on_key(Key::Up), "typing, Up picks nothing");
}

#[test]
fn a_sent_message_is_deleted_for_everyone_or_here_only() {
    let mut m = composing();
    m.on_key(Key::Up);
    assert!(m.on_key(Key::Delete));
    assert_eq!(m.confirm, Some(Confirm::Item(1000, true)));
    assert!(m.notice.contains("for everyone"));
    m.on_key(Key::Enter);
    assert_eq!(m.outbox, [Cmd::DeleteItem(here(), 1000, Everyone::Yes)]);
    assert_eq!(m.outbox[0].text(), "/_delete item @7 1000 broadcast");
    m.outbox.clear();
    m.on_key(Key::Delete);
    m.on_key(Key::Char('m'));
    assert_eq!(m.outbox, [Cmd::DeleteItem(here(), 1000, Everyone::No)]);
    assert_eq!(m.outbox[0].text(), "/_delete item @7 1000 internal");
}

#[test]
fn a_received_message_is_deleted_here_only_and_esc_keeps_it() {
    let mut m = composing();
    m.on_key(Key::Up);
    m.on_key(Key::Up);
    m.on_key(Key::Delete);
    assert_eq!(m.confirm, Some(Confirm::Item(999, false)));
    m.on_key(Key::Enter);
    assert_eq!(m.outbox, [Cmd::DeleteItem(here(), 999, Everyone::No)]);
    m.outbox.clear();
    m.on_key(Key::Delete);
    assert!(!m.on_key(Key::Char('x')), "no other key while it asks");
    assert!(m.compose.is_empty());
    m.on_key(Key::Esc);
    assert!(m.outbox.is_empty() && m.confirm.is_none() && m.notice.is_empty());
    assert_eq!(m.focus, Focus::Compose, "Esc answered the question, nothing else");
}

#[test]
fn delete_in_the_list_deletes_the_contact_and_the_core_takes_it_away() {
    let mut m = composing();
    m.focus = Focus::List;
    assert!(m.on_key(Key::Delete));
    assert_eq!(m.confirm, Some(Confirm::Chat(here())));
    m.on_key(Key::Enter);
    assert_eq!(m.outbox, [Cmd::DeleteChat(here())]);
    assert_eq!(m.outbox[0].text(), "/_delete @7 full");
    let gone = format!(r#"{{"type":"contactDeleted","contact":{{"contactId":{CONTACT}}}}}"#);
    assert!(m.apply(event(&gone)));
    assert!(m.chats.is_empty() && m.selected.is_none());
}

fn deletion(id: i64, mark: Option<&str>) -> String {
    let to = mark
        .map_or(String::from("null"), |t| format!(r#"{{"chatInfo":{},"chatItem":{t}}}"#, info()));
    format!(
        r#"{{"type":"chatItemsDeleted","byUser":false,"timed":false,"chatItemDeletions":[{{"deletedChatItem":{{"chatInfo":{},"chatItem":{}}},"toChatItem":{to}}}]}}"#,
        info(),
        item(id, "x")
    )
}

#[test]
fn what_the_core_deletes_leaves_the_window_or_leaves_a_mark() {
    let mut m = composing();
    m.on_key(Key::Up);
    assert!(m.apply(event(&deletion(1000, None))));
    assert!(open(&m).items.iter().all(|i| i.id != 1000));
    assert_eq!(m.picked, None, "the picked message went");
    let marked = item(999, "the old words")
        .replace(r#""itemId":999"#, r#""itemId":999,"itemDeleted":{"type":"deleted"}"#);
    m.apply(event(&deletion(999, Some(&marked))));
    let kept = open(&m).items.iter().find(|i| i.id == 999).unwrap();
    assert!(kept.deleted);
    assert_eq!(kept.text, DELETED, "what it said is not kept");
    let group = format!(
        r#"{{"type":"apiChats","chats":[{}]}}"#,
        chat(&ids(5, 5)).replace(
            &info(),
            r#"{"type":"group","groupInfo":{"groupId":3,"groupProfile":{"displayName":"g"}}}"#
        )
    );
    m.apply(event(&group));
    let at = m.find(ChatRef::group(3)).unwrap();
    m.apply(event(r#"{"type":"groupChatItemsDeleted","groupInfo":{"groupId":3},"chatItemIDs":[5],"byUser":false}"#));
    assert!(m.chats[at].items.is_empty());
}

#[test]
fn ctrl_t_sets_the_disappearing_time_and_messages_carry_it() {
    let mut m = composing();
    assert!(m.on_key(Key::Timer));
    assert_eq!(m.outbox, [Cmd::Timer(CONTACT, Some(300))]);
    assert_eq!(m.outbox[0].text(), r#"/_set prefs @7 {"timedMessages":{"allow":"yes","ttl":300}}"#);
    assert_eq!(m.notice, "messages disappear 5 min after reading");
    m.outbox.clear();
    m.compose = String::from("soon gone");
    m.on_key(Key::Enter);
    assert_eq!(m.outbox, [Cmd::SendTimed(here(), "soon gone".into(), 300)]);
    assert!(m.outbox[0].text().starts_with("/_send @7 ttl=300 json ["));
    for _ in 0..4 {
        m.on_key(Key::Timer);
    }
    assert_eq!(
        m.outbox.last().unwrap().text(),
        r#"/_set prefs @7 {"timedMessages":{"allow":"no"}}"#
    );
    assert_eq!(timer_words(Some(86_400)), "messages disappear 1 day after reading");
    assert_eq!(timer_words(Some(3 * 86_400)), "messages disappear 3 days after reading");
    assert_eq!(timer_words(Some(3600)), "messages disappear 1 h after reading");
    assert_eq!(timer_words(Some(604_800)), "messages disappear 1 week after reading");
}

#[test]
fn a_timed_message_says_so_and_a_name_the_core_sends_is_held() {
    let mut m = composing();
    let timed =
        item(1001, "t").replace(r#""itemId":1001"#, r#""itemId":1001,"itemTimed":{"ttl":300}"#);
    page(&mut m, &[timed]);
    assert!(open(&m).items.iter().find(|i| i.id == 1001).unwrap().timed);
    let left = format!(
        r#"{{"type":"contactDeletedByContact","contact":{{"contactId":{CONTACT},"profile":{{"displayName":"bo\u202Eb\u0007"}}}}}}"#
    );
    m.apply(event(&left));
    assert_eq!(m.notice, "“bob” deleted the contact; the chat stays here");
    assert!(open(&m).items.len() > 1, "the chat stays");
}
