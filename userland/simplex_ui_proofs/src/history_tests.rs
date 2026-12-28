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

//! Reading back through a chat. Nearing the oldest item kept, the view asks
//! the core for the page before it, once until it comes, and a page shorter
//! than asked for is the start of the chat. The view stays on the items it
//! shows while pages and new items arrive. Past KEEP the window lets go of
//! the end away from the view, the newest when the person reads far back,
//! and asks for it again once the view is back at the bottom. What an older
//! page carries is held as every string from the core is.

use crate::fixture::event;
use crate::model::chat::{KEEP, VIEW};
use crate::model::focus::Key;
use crate::model::state::Model;
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::{Cmd, PAGE};

pub const CONTACT: i64 = 7;

/* A chat keeps far more than the old 200, and more than one pane shows. */
const _: () = assert!(KEEP > 200 && VIEW < KEEP);

pub fn item(id: i64, text: &str) -> String {
    format!(
        r#"{{"chatDir":{{"type":"directRcv"}},"meta":{{"itemId":{id},"itemTs":"2026-12-28T10:00:00Z","itemStatus":{{"type":"rcvRead"}}}},"content":{{"msgContent":{{"type":"text","text":"{text}"}}}}}}"#
    )
}

pub fn info() -> String {
    format!(
        r#"{{"type":"direct","contact":{{"contactId":{CONTACT},"profile":{{"displayName":"bob"}}}}}}"#
    )
}

pub fn chat(items: &[String]) -> String {
    format!(
        r#"{{"chatInfo":{},"chatItems":[{}],"chatStats":{{"unreadCount":0}}}}"#,
        info(),
        items.join(",")
    )
}

pub fn ids(from: i64, to: i64) -> Vec<String> {
    (from..=to).map(|id| item(id, &format!("m{id}"))).collect()
}

pub fn page(m: &mut Model, items: &[String]) {
    assert!(m.apply(event(&format!(r#"{{"type":"apiChat","chat":{}}}"#, chat(items)))));
}

pub fn arrives(m: &mut Model, id: i64) {
    let ci = format!(r#"{{"chatInfo":{},"chatItem":{}}}"#, info(), item(id, "new"));
    assert!(m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#))));
}

pub fn here() -> ChatRef {
    ChatRef::direct(CONTACT)
}

/// A window with the one chat open and its newest page, ids `from..=to`.
pub fn opened(from: i64, to: i64) -> Model {
    let mut m = Model::new();
    m.outbox.clear();
    let list = format!(r#"{{"type":"apiChats","chats":[{}]}}"#, chat(&ids(to, to)));
    assert!(m.apply(event(&list)));
    assert_eq!(m.outbox, [Cmd::Chat(here())]);
    m.outbox.clear();
    page(&mut m, &ids(from, to));
    m
}

pub fn open(m: &Model) -> &crate::model::chat::Chat {
    m.current().unwrap()
}

/// The id of the item at the bottom of the view.
pub fn bottom(m: &Model) -> i64 {
    let c = open(m);
    c.items[c.items.len() - 1 - c.below].id
}

#[test]
fn nearing_the_oldest_asks_once_for_the_page_before_it() {
    let mut m = opened(951, 1000);
    assert!(m.on_key(Key::Scroll(8)));
    assert_eq!(m.outbox, [Cmd::Older(here(), 951)]);
    assert_eq!(Cmd::Older(here(), 951).text(), "/_get chat @7 before=951 count=50");
    m.outbox.clear();
    m.on_key(Key::Scroll(8));
    assert!(m.outbox.is_empty(), "asked once until it comes");
    let seen = bottom(&m);
    page(&mut m, &ids(901, 950));
    assert_eq!(open(&m).items.len(), 100);
    assert_eq!(bottom(&m), seen, "the view stays on what it showed");
    assert!(open(&m).older && open(&m).asked.is_none());
}

#[test]
fn a_short_page_is_the_start_of_the_chat() {
    let mut m = opened(951, 1000);
    m.on_key(Key::Scroll(8));
    m.outbox.clear();
    page(&mut m, &ids(941, 950));
    assert!(!open(&m).older);
    m.on_key(Key::Scroll(100));
    assert!(m.outbox.is_empty(), "nothing before the start is asked for");
    let mut short = opened(1, 20);
    short.on_key(Key::Scroll(3));
    assert!(short.outbox.is_empty(), "a first page shorter than asked holds the whole chat");
}

#[test]
fn a_full_page_with_items_the_window_cannot_read_still_leaves_more() {
    let mut m = opened(951, 1000);
    m.on_key(Key::Scroll(8));
    let mut older = ids(911, 950);
    older.extend((0..10).map(|_| String::from(r#"{"meta":{}}"#)));
    assert_eq!(older.len(), PAGE as usize);
    page(&mut m, &older);
    assert!(open(&m).older);
}

#[test]
fn the_view_stays_put_as_new_items_arrive_and_follows_when_at_the_bottom() {
    let mut m = opened(951, 1000);
    arrives(&mut m, 1001);
    assert_eq!(bottom(&m), 1001, "at the bottom the newest is shown");
    m.on_key(Key::Scroll(5));
    let seen = bottom(&m);
    arrives(&mut m, 1002);
    assert_eq!(bottom(&m), seen, "reading back, the view does not move");
    m.compose = String::from("hi");
    m.focus = crate::model::focus::Focus::Compose;
    assert!(m.on_key(Key::Enter));
    assert_eq!(open(&m).below, 0, "a message sent shows the newest");
    assert!(!m.on_key(Key::Scroll(-3)), "nothing newer than the newest");
}

/// Reads back from ids `top - 49..=top` until KEEP items are held.
fn filled() -> Model {
    let top = 100_000;
    let mut m = opened(top - 49, top);
    while open(&m).items.len() < KEEP {
        m.on_key(Key::Scroll(1_000_000));
        let Some(Cmd::Older(_, first)) = m.outbox.pop() else { panic!("{:?}", m.outbox) };
        page(&mut m, &ids(first - 50, first - 1));
    }
    m
}

#[test]
fn no_fixed_wall_reading_far_back_lets_go_of_the_newest_and_fetches_it_back() {
    let mut m = filled();
    assert_eq!(open(&m).items.len(), KEEP);
    let seen = bottom(&m);
    arrives(&mut m, 200_000);
    assert_eq!(open(&m).items.len(), KEEP);
    assert_eq!(bottom(&m), seen, "the item read stays");
    assert_eq!(open(&m).items[0].id, 100_000 - KEEP as i64 + 1, "the oldest stays");
    assert!(open(&m).newer);
    m.outbox.clear();
    m.on_key(Key::Scroll(-1_000_000));
    assert!(m.outbox.contains(&Cmd::Chat(here())), "back at the bottom, the newest asked for");
    assert!(!open(&m).newer);
}

#[test]
fn at_the_bottom_past_keep_the_oldest_goes_and_the_new_item_stays() {
    let mut m = filled();
    m.on_key(Key::Scroll(-1_000_000));
    arrives(&mut m, 200_000);
    assert_eq!(open(&m).items.len(), KEEP);
    assert_eq!(bottom(&m), 200_000);
    assert!(open(&m).older, "what went can be read back");
}

#[test]
fn an_older_page_is_held_as_every_string_from_the_core() {
    let mut m = opened(951, 1000);
    m.on_key(Key::Scroll(8));
    page(&mut m, &[item(950, "a\\u202Eb\\u001b[2Jc\\u200Dd")]);
    let c = open(&m);
    assert_eq!(c.items[0].text, "ab[2Jc\u{200D}d");
}
