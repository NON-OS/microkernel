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

//! The actions a person reaches by key alone: Ctrl+A accepts the oldest
//! contact request as /accept does, and says so when no one asked; the help
//! line under the chats names each key the window answers; and the first
//! name is asked under the words saying the session is live.

use crate::fixture::{event, ready};
use crate::link::script::script;
use crate::link::transcript::SESSION;
use crate::model::focus::Key;
use crate::model::says::{HOME_LIVE, KEYS, NO_REQUEST};
use crate::proto::cmd::Cmd;

#[test]
fn ctrl_a_accepts_the_oldest_request_and_says_when_there_is_none() {
    let mut m = ready();
    m.outbox.clear();
    assert!(m.on_key(Key::Accept));
    assert!(m.outbox.is_empty());
    assert_eq!(m.notice, NO_REQUEST);
    m.apply(event(script(SESSION).events[3]));
    assert!(m.notice.contains("Ctrl+A"), "the request says how to take it: {}", m.notice);
    assert!(m.on_key(Key::Accept));
    assert_eq!(m.outbox, [Cmd::Accept(4)]);
    assert!(m.requests.is_empty());
    assert_eq!(m.notice, "accepting “carol”");
}

#[test]
fn the_help_line_names_every_key_of_an_action() {
    for key in ["Ctrl+N", "Ctrl+D", "Ctrl+L", "Ctrl+A"] {
        assert!(KEYS.iter().any(|k| k.starts_with(key)), "{key}");
    }
}

#[test]
fn the_session_is_said_to_be_live_before_a_name() {
    assert!(HOME_LIVE.contains("live") && HOME_LIVE.contains("powers off"));
}

#[test]
fn the_header_says_how_far_the_window_is_in_plain_words() {
    use crate::model::focus::Conn;
    use crate::model::says::{link_words, LINK_DOWN, LINK_WAITING};
    assert_eq!(link_words(Conn::Offline), LINK_DOWN);
    assert_eq!(link_words(Conn::Waiting), LINK_WAITING);
    assert_eq!(link_words(Conn::Ready), "", "nothing once the chats are there");
    for words in [LINK_DOWN, LINK_WAITING] {
        assert!(!words.contains("core") && !words.contains('.'), "{words}");
    }
}

#[test]
fn with_no_chat_yet_the_pane_says_each_way_to_begin() {
    use crate::model::says::{nothing_open, CHOOSE_CHAT, NO_CHATS};
    use crate::model::state::Model;
    let mut m = Model::new();
    assert!(m.apply(event(r#"{"type":"apiChats","chats":[]}"#)));
    assert_eq!(nothing_open(&m), NO_CHATS);
    for (key, does) in [("Ctrl+D", Key::Address), ("Ctrl+N", Key::Invite), ("Ctrl+L", Key::Connect)]
    {
        let way = crate::model::begin::WAYS.iter().find(|w| w.keys == key).expect(key);
        assert_eq!(way.key, does, "{key} is the row's key");
        m.outbox.clear();
        m.focus = crate::model::focus::Focus::List;
        m.on_key(does);
        assert!(
            !m.outbox.is_empty() || m.focus != crate::model::focus::Focus::List,
            "{key} does something"
        );
    }
    assert_eq!(nothing_open(&crate::history_tests::opened(1, 3)), CHOOSE_CHAT);
}
