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

//! The serial lines of a development build: in a build without
//! `invitation-line`, as every release is, a one-time link and the steps of
//! a chat make no line and the window's model holds none; with it, one line
//! naming the link and nothing more, its control bytes gone, and one fixed
//! line for each step that names no one and carries no text.

use crate::fixture::{event, ready};
use crate::history_tests::{info, item, opened};
use crate::model::dev_line::{invitation_line, step_line, Step};
use crate::model::says::NOT_ALLOWED;
use crate::model::state::Model;

/// An address made, a contact joined, a message received and one sent, and
/// a file received whole, as the core says each.
fn a_chat(m: &mut Model) {
    let made = r#"{"type":"userContactLinkCreated","connLinkContact":{"connFullLink":"simplex:/contact#secret"}}"#;
    m.apply(event(made));
    m.apply(event(made));
    let joined = r#"{"type":"contactConnected","contact":{"contactId":9,"profile":{"displayName":"carol"}}}"#;
    m.apply(event(joined));
    let got = item(40, "the secret plan").replace("rcvRead", "rcvNew");
    let sent = item(41, "my reply").replace("directRcv", "directSnd").replace("rcvRead", "sndSent");
    for it in [got, sent] {
        let ci = format!(r#"{{"chatInfo":{},"chatItem":{it}}}"#, info());
        m.apply(event(&format!(r#"{{"type":"newChatItems","chatItems":[{ci}]}}"#)));
    }
    let file = item(42, "").replace(
        r#""content":"#,
        r#""file":{"fileId":42,"fileName":"photo.jpg","fileSize":12,"fileStatus":{"type":"rcvComplete"}},"content":"#,
    );
    let done = format!(
        r#"{{"type":"rcvFileComplete","chatItem":{{"chatInfo":{},"chatItem":{file}}}}}"#,
        info()
    );
    m.apply(event(&done));
    for (by_user, timed) in [(true, false), (false, true), (false, false)] {
        let gone = format!(
            r#"{{"type":"chatItemsDeleted","byUser":{by_user},"timed":{timed},"chatItemDeletions":[{{"deletedChatItem":{{"chatInfo":{},"chatItem":{}}},"toChatItem":null}}]}}"#,
            info(),
            item(40, "the secret plan")
        );
        m.apply(event(&gone));
    }
}

fn invitation(link: &str) -> String {
    format!(r#"{{"type":"invitation","connLinkInvitation":{{"connFullLink":"{link}"}}}}"#)
}

const LINK: &str = "https://simplex.chat/invitation#/?v=2-7&smp=smp%3A%2F%2Fk%40h";

#[cfg(not(feature = "invitation-line"))]
#[test]
fn a_build_without_the_feature_makes_no_line() {
    assert_eq!(invitation_line(LINK), None);
    let mut m = ready();
    assert!(m.apply(event(&invitation(LINK))));
    assert!(m.panel.is_some(), "the link is still shown on screen");
    assert!(m.serial.is_empty());
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_the_link_on_one_line() {
    let line = format!("[SIMPLEX] invitation: {LINK}");
    assert_eq!(invitation_line(LINK).as_deref(), Some(line.as_str()));
    let mut m = ready();
    assert_eq!(m.serial, ["[SIMPLEX] core ready"]);
    m.serial.clear();
    assert!(m.apply(event(&invitation(LINK))));
    assert_eq!(m.serial, [line]);
    let held = invitation_line("a\nb\u{1b}[2J").unwrap();
    assert!(!held.chars().any(char::is_control), "{held:?}");
}

#[cfg(not(feature = "invitation-line"))]
#[test]
fn a_build_without_the_feature_says_no_step_of_a_chat() {
    let all = [
        Step::CoreReady,
        Step::ServerSet,
        Step::AddressMade,
        Step::Joined,
        Step::Sent,
        Step::Received,
        Step::FileDone,
        Step::DeletedByContact,
        Step::Kept,
        Step::Saved,
        Step::NameAsked,
        Step::NotAllowed,
    ];
    for step in all {
        assert_eq!(step_line(step), None);
    }
    let mut m = opened(1, 3);
    m.serial.clear();
    a_chat(&mut m);
    assert!(m.serial.is_empty(), "{:?}", m.serial);
    assert!(m.stopped(NOT_ALLOWED));
    assert_eq!(m.notice, NOT_ALLOWED, "the window still says why");
    assert!(m.asked_name());
    assert_eq!(m.notice, crate::model::says::NO_PROFILE, "the window still asks");
    assert!(m.serial.is_empty(), "{:?}", m.serial);
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_a_server_is_set_once_the_core_took_it() {
    let mut m = ready();
    m.serial.clear();
    m.server = Some(crate::model::servers::Server::Testing("smp://k@smp.example.org".into()));
    m.apply(event(r#"{"type":"serverTestResult","testFailure":null}"#));
    assert!(m.serial.is_empty(), "passed its test, not set yet: {:?}", m.serial);
    m.apply(event(r#"{"type":"cmdOk"}"#));
    assert_eq!(m.serial, ["[SIMPLEX] server set"]);
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_each_step_once_without_a_name_or_text() {
    assert_eq!(step_line(Step::FileDone).as_deref(), Some("[SIMPLEX] file received"));
    let mut m = opened(1, 3);
    m.serial.clear();
    a_chat(&mut m);
    assert_eq!(
        m.serial,
        [
            "[SIMPLEX] address made",
            "[SIMPLEX] contact joined",
            "[SIMPLEX] message received",
            "[SIMPLEX] message sent",
            "[SIMPLEX] file received",
            "[SIMPLEX] message deleted by contact",
        ],
        "the address once, though the core said it twice; a deletion of the person's own \
         or by its time makes no line"
    );
    for line in &m.serial {
        for leak in ["secret", "carol", "bob", "plan", "reply", "photo"] {
            assert!(!line.contains(leak), "{line}");
        }
    }
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_the_core_is_ready_once_per_channel() {
    let mut m = Model::new();
    let chats = r#"{"type":"apiChats","chats":[]}"#;
    m.apply(event(chats));
    m.apply(event(chats));
    assert_eq!(m.serial, ["[SIMPLEX] core ready"], "once, though the chats came twice");
    m.conn = crate::model::focus::Conn::Waiting;
    m.apply(event(chats));
    assert_eq!(m.serial.len(), 2, "again on a channel up again: {:?}", m.serial);
}

#[cfg(not(feature = "invitation-line"))]
#[test]
fn a_build_without_the_feature_says_nothing_when_the_core_is_ready() {
    let mut m = Model::new();
    m.apply(event(r#"{"type":"apiChats","chats":[]}"#));
    assert!(m.serial.is_empty(), "{:?}", m.serial);
}

/// The window stopped on setup's choice, asked again and refused again, as
/// it is every few seconds until the person allows it.
#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_once_that_setup_stopped_the_window() {
    use crate::model::focus::Focus;
    use crate::model::says::NOT_SET_UP;
    let mut m = Model::new();
    m.focus = Focus::Named;
    assert!(m.stopped(NOT_ALLOWED));
    assert!(!m.stopped(NOT_ALLOWED), "the same reason again changes nothing");
    assert_eq!(m.notice, NOT_ALLOWED);
    assert_eq!(m.focus, Focus::List, "no name is asked for on a stopped window");
    assert_eq!(m.serial, ["[SIMPLEX] stopped: setup runs only NONOS software"]);
    assert!(m.stopped(NOT_SET_UP));
    assert_eq!(m.serial.len(), 1, "another reason makes no line: {:?}", m.serial);
    assert!(m.stopped(NOT_ALLOWED));
    assert_eq!(m.serial.len(), 2, "setup's choice again after another: {:?}", m.serial);
}

/// The box's answers to the start's ask and to `/keep`, as `(kept, saved)`.
#[cfg(feature = "invitation-line")]
fn kept_said(m: &mut Model, answers: &[(u8, u8)]) {
    use crate::model::box_ask::{answer, BoxAsk};
    use nonos_serve_wire::boxed::{box_put, BOX_HEADER, KEEP, KEEP_ON};
    for &(kept, saved) in answers {
        let mut frame = vec![0u8; BOX_HEADER + 2];
        let n = box_put(&mut frame, KEEP, 0, &[kept, saved]).unwrap();
        let ask = BoxAsk::Keep(KEEP_ON);
        let a = answer(&ask, &frame[..n]).unwrap();
        m.box_answered(&ask, &a);
    }
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_the_chats_kept_and_saved_once_each() {
    use nonos_serve_wire::boxed::{
        KEPT_KEPT, KEPT_LIVE, SAVED_DONE, SAVED_NOT_YET, SAVED_UNFINISHED,
    };
    let mut m = ready();
    m.serial.clear();
    kept_said(&mut m, &[(KEPT_LIVE, SAVED_NOT_YET)]);
    assert!(m.serial.is_empty(), "live chats are not kept: {:?}", m.serial);
    kept_said(&mut m, &[(KEPT_KEPT, SAVED_NOT_YET), (KEPT_KEPT, SAVED_UNFINISHED)]);
    assert_eq!(m.serial, ["[SIMPLEX] chats kept"], "kept once, saving or not saved yet");
    kept_said(&mut m, &[(KEPT_KEPT, SAVED_DONE), (KEPT_KEPT, SAVED_DONE)]);
    assert_eq!(m.serial, ["[SIMPLEX] chats kept", "[SIMPLEX] chats saved"], "saved once");
    kept_said(&mut m, &[(KEPT_KEPT, SAVED_UNFINISHED), (KEPT_KEPT, SAVED_DONE)]);
    assert_eq!(m.serial.len(), 3, "saved again after a save not whole: {:?}", m.serial);
    kept_said(&mut m, &[(KEPT_LIVE, SAVED_NOT_YET), (KEPT_KEPT, SAVED_DONE)]);
    assert_eq!(
        m.serial[3..],
        ["[SIMPLEX] chats kept", "[SIMPLEX] chats saved"],
        "forgotten, then kept again"
    );
}

/// A window started again on kept chats: the box answers its first ask kept
/// and saved, and both lines come at once.
#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_kept_chats_found_at_the_start() {
    use nonos_serve_wire::boxed::{KEPT_KEPT, SAVED_DONE};
    let mut m = ready();
    m.serial.clear();
    kept_said(&mut m, &[(KEPT_KEPT, SAVED_DONE)]);
    assert_eq!(m.serial, ["[SIMPLEX] chats kept", "[SIMPLEX] chats saved"]);
}

/// A core with no profile ended without listening: the window gives the
/// name field the keys and says on serial that it asks, never the name.
#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_when_the_name_is_asked() {
    use crate::model::focus::Focus;
    use crate::model::says::NO_PROFILE;
    let mut m = Model::new();
    m.focus = Focus::List;
    m.name = String::from("carol");
    assert!(m.asked_name());
    assert_eq!((m.focus, m.notice.as_str()), (Focus::Name, NO_PROFILE));
    assert_eq!(m.serial, ["[SIMPLEX] name asked"]);
    assert!(!m.serial[0].contains("carol"));
}

/// The first contact to connect, with no chat open yet: its chat opens, so
/// what the person types next is a message to them. It used to stay shut,
/// the pane showed the ways to begin and took no letter. A contact who
/// connects while another chat is open leaves that chat open.
#[test]
fn the_first_contact_to_connect_opens_its_chat_for_the_first_message() {
    use crate::key_tests::type_text;
    use crate::model::focus::Key;
    use crate::proto::cmd::Cmd;
    let mut m = Model::new();
    m.outbox.clear();
    m.apply(event(r#"{"type":"apiChats","chats":[]}"#));
    assert!(m.begins(), "no chat: the ways to begin");
    m.apply(event(r#"{"type":"contactConnected","contact":{"contactId":9,"profile":{"displayName":"carol"}}}"#));
    let carol = m.current().map(|c| c.chat).expect("carol's chat is open");
    assert!(!m.begins());
    type_text(&mut m, "hello carol");
    assert!(m.on_key(Key::Enter));
    assert!(
        m.outbox
            .iter()
            .any(|c| matches!(c, Cmd::Send(to, t) if *to == carol && t == "hello carol")),
        "{:?}",
        m.outbox
    );
    m.apply(event(r#"{"type":"contactConnected","contact":{"contactId":10,"profile":{"displayName":"dave"}}}"#));
    assert_eq!(m.current().map(|c| c.chat), Some(carol), "the open chat stays open");
}
