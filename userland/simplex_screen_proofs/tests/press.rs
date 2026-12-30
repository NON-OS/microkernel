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

//! The window walked with the pointer alone: a press on a chat opens it,
//! a press on the compose line gives it the keys, and a press on the search
//! hint, on a key under the list or on a way to begin a chat does what that
//! key does. Its own binary:
//! the screens change the display scale, which is one for the process.

use nonos_app_skeleton::measure_ttf;
use simplex_screen_proofs::model::begin::WAYS;
use simplex_screen_proofs::model::focus::{Focus, Key};
use simplex_screen_proofs::model::panel::{Panel, PanelKind};
use simplex_screen_proofs::model::says::KEYS;
use simplex_screen_proofs::model::says::NO_CHATS;
use simplex_screen_proofs::model::screen::Screen;
use simplex_screen_proofs::model::state::Model;
use simplex_screen_proofs::proto::cmd::Cmd;
use simplex_screen_proofs::proto::envelope::incoming;
use simplex_screen_proofs::ui::hit::{
    compose_at, foot, press, rows, ways_at, ways_words, Press, KEY_GAP,
};
use simplex_screen_proofs::ui::metrics::{small_px, Metrics, PAD};

/// The content area the window opens with on a 720p canvas.
const SIZE: (u32, u32) = (958, 536);

/// A list of `n` contacts, c100 onward, the first one open.
fn listed(n: i64) -> Model {
    let mut m = Model::new();
    let chats: Vec<String> = (100..100 + n)
        .map(|id| {
            format!(r#"{{"chatInfo":{{"type":"direct","contact":{{"contactId":{id},"profile":{{"displayName":"c{id}"}}}}}},"chatItems":[],"chatStats":{{"unreadCount":0}}}}"#)
        })
        .collect();
    m.apply(
        incoming(&format!(r#"{{"resp":{{"type":"apiChats","chats":[{}]}}}}"#, chats.join(",")))
            .unwrap(),
    );
    m.outbox.clear();
    m
}

fn at(m: &Model, x: u32, y: u32) -> Option<Press> {
    press(m, Screen::Chats, Metrics::now(), SIZE, x as i32, y as i32)
}

/// The middle of each key's words under the list, by what it says.
fn keys() -> Vec<(String, u32, u32)> {
    let m = Metrics::now();
    let list_w = m.list_w(SIZE.0);
    let f = foot(m, list_w, SIZE.1);
    let width = |s: &str| measure_ttf(s, small_px()).max(0) as u32;
    let mut out = Vec::new();
    for (n, line) in f.lines.iter().enumerate() {
        let mut left = m.px(PAD);
        for word in line.split(KEY_GAP) {
            out.push((word.to_string(), left + width(word) / 2, f.y + n as u32 * f.line_h + 6));
            left += width(word) + width(KEY_GAP);
        }
    }
    out
}

fn key_at(word: &str) -> (u32, u32) {
    keys().into_iter().find(|(w, ..)| w == word).map(|(_, x, y)| (x, y)).expect(word)
}

#[test]
fn a_press_on_a_row_opens_that_chat() {
    let mut m = listed(6);
    let m_ = Metrics::now();
    let shown = rows(&m, m_, m_.list_w(SIZE.0), SIZE.1);
    assert_eq!(shown.len(), m.chats.len(), "every chat has a row");
    for (i, top) in shown {
        assert_eq!(at(&m, 30, top + 10), Some(Press::Chat(i)));
    }
    let carol = m.chats.iter().position(|c| c.name == "c103").unwrap();
    let top = rows(&m, m_, m_.list_w(SIZE.0), SIZE.1).into_iter().find(|r| r.0 == carol).unwrap().1;
    let Some(Press::Chat(i)) = at(&m, 30, top + 30) else { panic!("a row") };
    assert!(m.open_at(i));
    assert_eq!((m.selected, m.focus), (Some(m.chats[carol].chat), Focus::List));
    assert_eq!(m.outbox, [Cmd::Chat(m.chats[carol].chat)], "its messages are asked for");
}

#[test]
fn a_press_on_a_row_of_a_long_list_opens_the_chat_drawn_there() {
    let mut m = Model::new();
    let chats: Vec<String> = (100..140)
        .map(|id| {
            format!(r#"{{"chatInfo":{{"type":"direct","contact":{{"contactId":{id},"profile":{{"displayName":"c{id}"}}}}}},"chatItems":[],"chatStats":{{"unreadCount":0}}}}"#)
        })
        .collect();
    m.apply(
        incoming(&format!(r#"{{"resp":{{"type":"apiChats","chats":[{}]}}}}"#, chats.join(",")))
            .unwrap(),
    );
    m.select(39);
    let m_ = Metrics::now();
    let shown = rows(&m, m_, m_.list_w(SIZE.0), SIZE.1);
    let &(last, top) = shown.last().unwrap();
    assert_eq!(last, 39, "the selected chat is in view at the bottom");
    assert_eq!(at(&m, 30, top + 5), Some(Press::Chat(39)));
    let &(first, top) = shown.first().unwrap();
    assert!(first > 0, "the list is scrolled");
    assert_eq!(at(&m, 30, top + 5), Some(Press::Chat(first)));
}

#[test]
fn the_compose_line_and_the_search_hint_take_a_press() {
    let mut m = listed(6);
    m.focus = Focus::List;
    let m_ = Metrics::now();
    let lw = m_.list_w(SIZE.0);
    let (x, y, w, h) = compose_at(m_, lw + 1, SIZE.0 - lw - 1, SIZE.1);
    assert_eq!(at(&m, x + w / 2, y + h / 2), Some(Press::Compose));
    assert!(m.press_compose() && m.focus == Focus::Compose);
    assert_eq!(
        at(&m, x + w / 2, y.saturating_sub(40)),
        None,
        "the messages are not the compose line"
    );
    assert_eq!(at(&m, 40, 20), Some(Press::Key(Key::Search)));
    m.panel = Some(Panel { kind: PanelKind::Address, link: "https://simplex.chat/a#x".into() });
    assert_eq!(at(&m, x + w / 2, y + h / 2), None, "no compose line under a link shown whole");
    assert_eq!(press(&m, Screen::Chats, m_, SIZE, -5, 20), None);
}

#[test]
fn each_key_under_the_list_does_what_it_says_when_pressed() {
    let m = listed(6);
    let words: Vec<String> = keys().into_iter().map(|k| k.0).collect();
    assert_eq!(words, KEYS, "every key is drawn, in its order");
    for (word, key) in [
        ("Ctrl+N invite", Key::Invite),
        ("Ctrl+D address", Key::Address),
        ("Ctrl+L connect", Key::Connect),
        ("Ctrl+A accept", Key::Accept),
    ] {
        let (x, y) = key_at(word);
        assert_eq!(at(&m, x, y), Some(Press::Key(key)), "{word}");
    }
    let (x, y) = key_at("Ctrl+N invite");
    let gap = x + measure_ttf("Ctrl+N invite", small_px()) as u32 / 2 + 3;
    assert_eq!(at(&m, gap, y), None, "the gap between two keys is none of them");
}

#[test]
fn a_request_is_accepted_and_a_chat_opened_with_the_pointer_alone() {
    let mut m = listed(6);
    m.focus = Focus::List;
    m.requests.push((4, "carol".into()));
    let (x, y) = key_at("Ctrl+A accept");
    let Some(Press::Key(k)) = at(&m, x, y) else { panic!("the accept key") };
    /* The first press shows who asks; the press after a frame drew it takes it. */
    m.on_key(k);
    assert!(m.outbox.is_empty(), "taken before the asker was shown");
    let mut px = vec![0u32; (SIZE.0 * SIZE.1) as usize];
    let view = simplex_screen_proofs::ui::view::View::new(&m, Screen::Chats, None);
    let mut fb = nonos_app_skeleton::PaintBuffer {
        pixels: &mut px,
        stride_words: SIZE.0,
        width: SIZE.0,
        height: SIZE.1,
    };
    simplex_screen_proofs::ui::paint::paint(&mut fb, &view);
    m.on_key(k);
    assert_eq!(m.outbox, [Cmd::Accept(4)]);
    m.outbox.clear();
    m.panel = Some(Panel { kind: PanelKind::Invitation, link: "https://simplex.chat/i#x".into() });
    let m_ = Metrics::now();
    let (i, top) = rows(&m, m_, m_.list_w(SIZE.0), SIZE.1)[1];
    let Some(Press::Chat(at_)) = at(&m, 30, top + 10) else { panic!("a row") };
    assert_eq!(at_, i);
    assert!(m.open_at(at_));
    assert!(m.panel.is_none(), "the chat pressed shows, over the link");
    m.confirm = Some(simplex_screen_proofs::model::delete::Confirm::Forget);
    assert!(!m.open_at(0), "a question open takes no press");
}

#[test]
fn with_no_chat_open_each_way_to_begin_does_what_its_key_does_when_pressed() {
    let m_ = Metrics::now();
    let lw = m_.list_w(SIZE.0);
    let words = ways_words(m_, SIZE.0 - lw - 1, NO_CHATS).len();
    let rows = ways_at(m_, lw + 1, SIZE.0 - lw - 1, SIZE.1, words);
    for (n, way) in WAYS.iter().enumerate() {
        let mut m = listed(0);
        m.focus = Focus::List;
        let (x, y, w, h) = rows[n];
        let Some(Press::Key(key)) = at(&m, x + w / 2, y + h / 2) else { panic!("{}", way.says) };
        assert_eq!(key, way.key);
        assert!(m.on_key(key), "{}", way.says);
        match key {
            Key::Invite => assert_eq!(m.outbox, [Cmd::Invite]),
            Key::Address => assert_eq!(m.outbox, [Cmd::MakeAddress]),
            _ => assert_eq!(m.focus, Focus::Link, "the link field opens"),
        }
        assert_eq!(at(&m, x + w / 2, y + h + 2), None, "the gap below a row is none");
        assert_eq!(at(&m, x + w + 2, y + h / 2), None, "right of a row is none");
    }
    let m = listed(0);
    let (x, y, w, h) = compose_at(m_, lw + 1, SIZE.0 - lw - 1, SIZE.1);
    assert_eq!(at(&m, x + w / 2, y + h / 2), None, "no message field to press");
    let mut open = listed(3);
    open.focus = Focus::List;
    let (x, y, w, h) = rows[1];
    assert_eq!(at(&open, x + w / 2, y + h / 2), None, "with a chat open the rows are gone");
}
