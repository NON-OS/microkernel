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

//! A channel to the core lost once up: the window says so, keeps what it had
//! not sent, tells a new channel the network first, and starts the core again
//! a bounded number of times.

use crate::fixture::ready;
use crate::model::focus::Conn;
use crate::model::lost::LOST;
use crate::model::start::{Phase, Start, DID_NOT_START, EBUSY, EVERY_MS, LOOK_MS, MAX_STARTS};
use crate::model::start_lost::{KEEPS_CLOSING, MAX_LOSSES};
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::Cmd;
use crate::proto::envelope::Incoming;
use crate::start_tests::launch_at;

fn send(id: i64, text: &str) -> Cmd {
    Cmd::Send(ChatRef::direct(id), text.into())
}

#[test]
fn a_flush_keeps_the_command_the_channel_went_down_on_and_all_after_it() {
    let mut m = ready();
    m.outbox = vec![send(1, "a"), send(1, "b"), send(1, "c")];
    let mut sent = Vec::new();
    let all = m.flush(|c| {
        sent.push(c.clone());
        sent.len() < 2
    });
    assert!(!all);
    assert_eq!(sent, [send(1, "a"), send(1, "b")]);
    assert_eq!(
        m.outbox,
        [send(1, "b"), send(1, "c")],
        "b may not have gone whole: it is sent again"
    );
    assert!(m.flush(|_| true));
    assert!(m.outbox.is_empty());
}

#[test]
fn a_lost_channel_is_said_and_a_new_one_is_told_the_network_before_the_person_s_messages() {
    let mut m = ready();
    assert_eq!(m.conn, Conn::Ready);
    m.outbox = vec![send(4, "still here"), Cmd::Chats, Cmd::Network, send(4, "and this")];
    m.lost();
    assert_eq!(m.conn, Conn::Offline);
    assert_eq!(m.notice, LOST);
    assert_eq!(
        m.outbox,
        [Cmd::Network, Cmd::FilesFolder, Cmd::Chats, send(4, "still here"), send(4, "and this")]
    );
    let chats = crate::fixture::recorded("/_get chats 1 pcc=on");
    assert!(m.apply(Incoming { corr: None, resp: chats }));
    assert_eq!(m.conn, Conn::Ready);
    assert!(m.notice.is_empty(), "the notice goes once the chats are back");
}

#[test]
fn a_lost_channel_launches_the_core_again_and_a_busy_one_is_reconnected_to() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, 0);
    s.found();
    s.lost(at + 1000);
    assert_eq!(s.phase, Phase::Launch(None), "no name: the core has its profile");
    assert!(s.tick(at + 1000 + EVERY_MS - 1).launch.is_none(), "a whole EVERY_MS after the loss");
    let (w, again) = launch_at(&mut s, at + 1000 + EVERY_MS, EBUSY);
    assert_eq!(w, None);
    let gap = crate::model::start::look_gap(1);
    assert!(s.tick(again + gap).look, "a running core's endpoint is looked for");
    s.found();
    assert_eq!(s.phase, Phase::Up);
}

#[test]
fn a_core_started_again_that_never_listens_is_stopped_on_not_asked_a_name() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, 0);
    s.found();
    s.lost(at + 10);
    let mut at = at + 10 + EVERY_MS;
    for _ in 0..MAX_STARTS {
        let (w, then) = launch_at(&mut s, at, 0);
        assert_eq!(w, None, "the core has its profile");
        assert_ne!(s.phase, Phase::Ask);
        at = then + LOOK_MS;
    }
    s.tick(at);
    assert_eq!(s.phase, Phase::Stopped(DID_NOT_START));
}

#[test]
fn a_core_that_keeps_closing_is_stopped_on_unless_a_frame_comes_between() {
    let mut s = Start::new();
    let mut now = 0;
    let close = |s: &mut Start, now: &mut i64| {
        let (_, at) = launch_at(s, *now, 0);
        s.found();
        s.lost(at + 10);
        *now = at + 10 + EVERY_MS;
    };
    for _ in 0..MAX_LOSSES {
        close(&mut s, &mut now);
    }
    assert_eq!(s.phase, Phase::Launch(None), "MAX_LOSSES in a row are still started again");
    let (_, at) = launch_at(&mut s, now, 0);
    s.found();
    s.steady();
    s.lost(at + 10);
    now = at + 10 + EVERY_MS;
    assert_eq!(s.phase, Phase::Launch(None), "a frame between resets the count");
    for _ in 1..MAX_LOSSES {
        close(&mut s, &mut now);
    }
    assert_eq!(s.phase, Phase::Launch(None));
    close(&mut s, &mut now);
    assert_eq!(s.phase, Phase::Stopped(KEEPS_CLOSING));
    let step = s.tick(now + EVERY_MS);
    assert!(step.launch.is_none() && !step.look, "a stopped start asks nothing");
}

#[test]
fn a_loss_while_not_up_changes_nothing() {
    let mut s = Start::new();
    s.lost(5);
    assert_eq!(s.phase, Phase::Launch(None));
    let (_, at) = launch_at(&mut s, 0, 0);
    s.lost(at + 1);
    assert!(matches!(s.phase, Phase::Look { .. }));
}

/// The core stopped as a message was going: it may have sent it whole. The
/// message waits until the core has said its chats; found as the last one
/// written in its chat, it is not sent again and the window says so; not
/// found, it is sent. Nothing goes twice, and nothing is dropped unsaid.
#[test]
fn a_message_the_core_sent_before_it_stopped_is_not_sent_twice() {
    use crate::model::lost::ALREADY_SENT;
    let (chat, text) = ready()
        .chats
        .iter()
        .find_map(|c| c.items.last().filter(|i| i.sent).map(|i| (c.chat, i.text.clone())))
        .expect("a recorded chat whose last item was written here");
    let mut m = ready();
    m.outbox = vec![Cmd::Send(chat, text.clone()), send(4, "after it")];
    m.lost();
    let mut sent = Vec::new();
    m.flush(|c| {
        sent.push(c.clone());
        true
    });
    assert_eq!(sent, [Cmd::Network, Cmd::FilesFolder, Cmd::Chats], "no message before the chats");
    assert_eq!(m.outbox, [Cmd::Send(chat, text.clone()), send(4, "after it")]);
    let chats = crate::fixture::recorded("/_get chats 1 pcc=on");
    assert!(m.apply(Incoming { corr: None, resp: chats }));
    assert_eq!(m.outbox, [send(4, "after it")], "the one already in the chat is not sent again");
    assert_eq!(m.notice, ALREADY_SENT);
    assert!(m.flush(|_| true));

    // Not in the chat: it is sent, with nothing said.
    let mut m = ready();
    m.outbox = vec![Cmd::Send(chat, format!("{text} and more"))];
    m.lost();
    m.flush(|_| true);
    let chats = crate::fixture::recorded("/_get chats 1 pcc=on");
    m.apply(Incoming { corr: None, resp: chats });
    assert_eq!(m.outbox, [Cmd::Send(chat, format!("{text} and more"))]);
    assert!(m.notice.is_empty());
}

/// What the window says when its chat program stops or is lost names
/// SimpleX, never "the core", and a stop says what to do next.
#[test]
fn a_stop_says_simplex_and_what_to_do() {
    use crate::model::files::why_words;
    use crate::model::lost::ALREADY_SENT;
    use crate::proto::file::Why;
    for said in [LOST, ALREADY_SENT, DID_NOT_START, KEEPS_CLOSING, why_words(Why::Other)] {
        assert!(!said.contains("core"), "{said}");
        assert!(said.contains("SimpleX"), "{said}");
    }
    for stop in [DID_NOT_START, KEEPS_CLOSING] {
        assert!(stop.contains("Try again") && stop.contains("restart"), "{stop}");
    }
}

#[test]
fn a_message_held_for_a_core_not_back_is_said_and_the_words_go_once_it_is() {
    use crate::model::focus::Key;
    use crate::model::lost::HELD;
    let mut m = ready();
    assert!(m.on_key(Key::Tab));
    crate::key_tests::type_text(&mut m, "hi");
    assert!(m.on_key(Key::Enter));
    assert_ne!(m.notice, HELD, "a core that has said its chats takes it at once");
    m.lost();
    crate::key_tests::type_text(&mut m, "later");
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.notice, HELD);
    assert!(!m.flush(|_| true), "it waits");
    let chats = crate::fixture::recorded("/_get chats 1 pcc=on");
    assert!(m.apply(Incoming { corr: None, resp: chats }));
    assert!(m.notice.is_empty(), "said no more once the chats are back");
}

#[test]
fn a_named_start_says_how_long_it_may_take() {
    use crate::model::says::STARTING_NAMED;
    use crate::model::start::WAIT_MS;
    assert_eq!(WAIT_MS, 10 * 60_000);
    assert!(STARTING_NAMED.contains("up to ten minutes"));
    let ui = include_str!("../../capsule_simplex_ui/src/ui/start.rs");
    assert!(ui.contains("String::from(crate::model::says::STARTING_NAMED)"));
}
