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

//! Notices: a message received in a chat that is not open raises one notice
//! of fixed words, which name neither the sender nor what was written; a
//! message sent, one in the open chat while the window holds the keyboard,
//! or a page of history raises none; one in the open chat while another
//! window holds the keyboard raises one; a
//! burst raises one, and the next waits QUIET_MS.

use crate::fixture::event;
use crate::history_tests::{ids, info, item, opened, page};
use crate::model::notify::{NOTICE, QUIET_MS};
use crate::model::state::Model;

/// A message from a second contact, 8, who is not the open chat.
fn from_other(m: &mut Model, id: i64, text: &str) {
    let other = info().replace(r#""contactId":7"#, r#""contactId":8"#).replace("bob", "carol");
    let unread = item(id, text).replace("rcvRead", "rcvNew");
    let ci = format!(r#"{{"chatInfo":{other},"chatItem":{unread}}}"#);
    assert!(m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#))));
}

#[test]
fn a_message_in_another_chat_raises_one_notice_of_fixed_words() {
    let mut m = opened(1, 3);
    assert!(!m.take_notice(0), "nothing came yet");
    from_other(&mut m, 50, "the secret plan");
    assert!(m.take_notice(1_000));
    assert!(!m.take_notice(1_001), "one notice for one message");
    assert_eq!(NOTICE, "a new SimpleX message");
    for leak in ["carol", "bob", "secret", "plan"] {
        assert!(!NOTICE.contains(leak), "{leak}");
    }
}

#[test]
fn a_burst_raises_one_and_the_next_waits() {
    let mut m = opened(1, 3);
    from_other(&mut m, 50, "a");
    assert!(m.take_notice(0));
    from_other(&mut m, 51, "b");
    from_other(&mut m, 52, "c");
    assert!(!m.take_notice(QUIET_MS - 1), "too soon after the last");
    assert!(m.take_notice(QUIET_MS), "then one for all that came");
    assert!(!m.take_notice(3 * QUIET_MS), "and none with nothing new");
}

#[test]
fn the_open_chat_a_sent_message_and_history_raise_none() {
    let mut m = opened(1, 3);
    let mine = item(60, "x").replace("directRcv", "directSnd").replace("rcvRead", "sndSent");
    let ci = format!(r#"{{"chatInfo":{},"chatItem":{mine}}}"#, info());
    m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#)));
    let open = item(61, "y").replace("rcvRead", "rcvNew");
    let ci = format!(r#"{{"chatInfo":{},"chatItem":{open}}}"#, info());
    m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#)));
    page(&mut m, &ids(70, 80));
    assert!(!m.take_notice(0));
}

#[test]
fn a_message_in_the_open_chat_raises_a_notice_only_while_the_window_is_behind() {
    let open_msg = |m: &mut Model, id: i64| {
        let unread = item(id, "z").replace("rcvRead", "rcvNew");
        let ci = format!(r#"{{"chatInfo":{},"chatItem":{unread}}}"#, info());
        m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#)));
    };
    let mut m = opened(1, 3);
    assert!(m.in_front, "in front until the window manager says otherwise");
    open_msg(&mut m, 60);
    assert!(!m.take_notice(0), "in front, the open chat is seen");
    m.in_front = false;
    open_msg(&mut m, 61);
    assert!(m.take_notice(0), "behind another window, it is not");
}
