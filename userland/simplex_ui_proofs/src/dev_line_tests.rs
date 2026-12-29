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
    assert!(m.apply(event(&invitation(LINK))));
    assert_eq!(m.serial, [line]);
    let held = invitation_line("a\nb\u{1b}[2J").unwrap();
    assert!(!held.chars().any(char::is_control), "{held:?}");
}

#[cfg(not(feature = "invitation-line"))]
#[test]
fn a_build_without_the_feature_says_no_step_of_a_chat() {
    for step in [Step::AddressMade, Step::Joined, Step::Sent, Step::Received, Step::FileDone] {
        assert_eq!(step_line(step), None);
    }
    let mut m = opened(1, 3);
    m.serial.clear();
    a_chat(&mut m);
    assert!(m.serial.is_empty(), "{:?}", m.serial);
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
        ],
        "the address once, though the core said it twice"
    );
    for line in &m.serial {
        for leak in ["secret", "carol", "bob", "plan", "reply", "photo"] {
            assert!(!line.contains(leak), "{line}");
        }
    }
}
