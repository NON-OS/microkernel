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

//! Connecting through a link from the keyboard: Ctrl+L opens the field, a
//! pasted link goes in it, Enter hands a SimpleX link to the core and goes
//! back to the list, and anything else is refused there with words saying
//! why, the field kept for a fix. Esc leaves without connecting.

use crate::fixture::ready;
use crate::key_tests::type_text;
use crate::model::connect::{joined, simplex_link};
use crate::model::focus::{Focus, Key};
use crate::model::says::{CONNECTING, NOT_A_LINK};
use crate::proto::cmd::Cmd;

const LINK: &str = "https://smp4.simplex.im/i#qwerty";

#[test]
fn a_pasted_link_is_handed_to_the_core() {
    let mut m = ready();
    m.outbox.clear();
    assert!(m.on_key(Key::Connect));
    assert_eq!(m.focus, Focus::Link);
    m.insert(&format!("  {LINK}\n"));
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.outbox, [Cmd::Connect(LINK.into())]);
    assert_eq!((m.focus, m.notice.as_str()), (Focus::List, CONNECTING));
    assert!(m.link.is_empty());
}

#[test]
fn what_is_no_simplex_link_is_refused_in_the_field() {
    let mut m = ready();
    m.outbox.clear();
    m.on_key(Key::Connect);
    type_text(&mut m, "hello there");
    assert!(m.on_key(Key::Enter));
    assert!(m.outbox.is_empty());
    assert_eq!((m.focus, m.notice.as_str()), (Focus::Link, NOT_A_LINK));
    assert_eq!(m.link, "hello there", "kept, to be fixed");
    assert!(m.on_key(Key::Esc));
    assert_eq!(m.focus, Focus::List);
    assert!(m.outbox.is_empty(), "Esc connects to nothing");
}

#[test]
fn only_the_two_schemes_with_something_after_them_are_links() {
    assert_eq!(simplex_link(LINK).as_deref(), Some(LINK));
    assert_eq!(simplex_link("simplex:/contact#abc").as_deref(), Some("simplex:/contact#abc"));
    for bad in ["https://", "simplex:/", "http://x/i#a", "ftp://x", "https://x/i#a b", ""] {
        assert_eq!(simplex_link(bad), None, "{bad:?}");
    }
}

#[test]
fn typing_in_the_field_goes_to_the_link_not_the_message() {
    let mut m = ready();
    m.on_key(Key::Connect);
    type_text(&mut m, "simplex:/x");
    assert_eq!((m.link.as_str(), m.compose.as_str()), ("simplex:/x", ""));
    assert!(m.on_key(Key::Backspace));
    assert_eq!(m.link, "simplex:/");
}

/// A one-time link in its full form, its keys made up: a queue on
/// a server, its keys, the versions it speaks.
const FULL: &str = "simplex:/invitation#/?v=2-7&smp=smp%3A%2F%2Fu2dS9sG8nMNURyZwqASV4yROM28Er0luVTx5X1CsMrU%3D%40smp4.simplex.im%2FKxJp2Tq9#%2F%3Fv%3D1-4%26dh%3DMCowBQYDK2VuAyEA&e2e=v%3D2-3%26x3dh%3DMEIwBQYDK2VvAzkA%2CMEIwBQYDK2VvAzkA";

/// The link a person pastes, in each shape SimpleX gives it on a phone,
/// each handed to the core as the link it is.
#[test]
fn a_link_from_a_phone_in_each_shape_is_handed_to_the_core_whole() {
    let web = FULL.replacen("simplex:/", "https://simplex.chat/", 1);
    let (half, rest) = FULL.split_at(60);
    let cases: [(String, &str); 9] = [
        (FULL.into(), FULL),
        (web.clone(), &web),
        (LINK.into(), LINK),
        ("simplex:/i#qwerty?h=smp4.simplex.im".into(), "simplex:/i#qwerty?h=smp4.simplex.im"),
        (format!("{LINK}   "), LINK),
        (format!("Https{}", &LINK[5..]), LINK),
        (format!("SIMPLEX{}", &FULL[7..]), FULL),
        (joined(&format!("{half}\n{rest}")), FULL),
        (joined(&format!("  {half} \r\n  {rest}  \r\n")), FULL),
    ];
    for (pasted, core) in &cases {
        let mut m = ready();
        m.outbox.clear();
        m.on_key(Key::Connect);
        assert!(m.takes_lines(), "the link field takes every line of a paste");
        m.insert(pasted);
        assert!(m.on_key(Key::Enter));
        assert_eq!(m.outbox, [Cmd::Connect((*core).into())], "{pasted:?}");
    }
    let mut m = ready();
    assert!(!m.takes_lines(), "the message line takes the first line of a paste");
    m.on_key(Key::Connect);
    m.on_key(Key::Esc);
    assert!(!m.takes_lines());
}

/// A space inside one line is no part of a link, and a scheme of the two
/// in other letters is still no scheme of them.
#[test]
fn a_space_inside_a_line_or_another_scheme_is_still_refused() {
    for bad in
        ["https://x/i#a b", "simplex: /x", "httpss://x", "Simplex:x", "\u{200B}https://x/i#a"]
    {
        assert_eq!(simplex_link(bad), None, "{bad:?}");
    }
    assert_eq!(joined("a\n\nb"), "ab");
    assert_eq!(joined(""), "");
}

/// A link the core could not read is said as that, with what to do: not
/// as a refusal to try again, which would fail the same way.
#[test]
fn a_link_the_core_cannot_read_says_to_ask_for_it_again() {
    use crate::fixture::event;
    use crate::model::says::BAD_LINK;
    let mut m = ready();
    m.on_key(Key::Connect);
    m.insert(LINK);
    m.on_key(Key::Enter);
    // The pinned core's answer to a link it cannot read, as it gave it on the host.
    m.apply(event(r#"{"type":"chatCmdError","chatError":{"type":"error","errorType":{"type":"invalidConnReq"}}}"#));
    assert_eq!(m.notice, BAD_LINK);
    assert!(BAD_LINK.contains("ask them to send it again") && BAD_LINK.contains("Ctrl+L"));
}

/// The answers of the pinned core to a link it opens nothing for, as it gave
/// them on the host: a link given twice, one spent, the address of a contact.
#[test]
fn a_link_that_opens_nothing_says_why_and_never_stays_connecting() {
    use crate::fixture::event;
    use crate::model::says::{GROUP_SHUT, HAVE_THEM, USED_LINK};
    let given = || {
        let mut m = ready();
        m.on_key(Key::Connect);
        m.insert(LINK);
        m.on_key(Key::Enter);
        assert_eq!(m.notice, CONNECTING);
        m
    };
    let auth = r#"{"type":"chatCmdError","chatError":{"type":"errorAgent","agentError":{"type":"SMP","serverAddress":"smp://k@smp4.simplex.im","smpErr":{"type":"AUTH"}},"agentConnId":""}}"#;
    for (answer, words) in [
        (
            r#"{"type":"connectionPlan","connectionPlan":{"type":"invitationLink","invitationLinkPlan":{"type":"connecting"}}}"#,
            HAVE_THEM,
        ),
        (
            r#"{"type":"connectionPlan","connectionPlan":{"type":"contactAddress","contactAddressPlan":{"type":"known","contact":{"contactId":4}}}}"#,
            HAVE_THEM,
        ),
        (r#"{"type":"contactAlreadyExists","contact":{"contactId":4}}"#, HAVE_THEM),
        (
            r#"{"type":"connectionPlan","connectionPlan":{"type":"groupLink","groupLinkPlan":{"type":"known"}}}"#,
            GROUP_SHUT,
        ),
        (auth, USED_LINK),
    ] {
        let mut m = given();
        assert!(m.apply(event(answer)), "{answer}");
        assert_eq!(m.notice, words, "{answer}");
    }
    let mut m = ready();
    m.apply(event(auth));
    assert_ne!(m.notice, USED_LINK, "no link was given: the answer is to something else");
}

/// `/connect` typed on the message line reads the link as Ctrl+L does: a
/// scheme a phone capitalised is mended, and what is no link is refused in
/// words, never sent to the contact of the open chat as a message.
#[test]
fn a_link_typed_after_connect_on_the_message_line_is_read_as_a_pasted_one() {
    let mut m = ready();
    m.outbox.clear();
    m.focus = Focus::Compose;
    let focus = m.focus;
    m.compose = String::from("/connect Https://smp4.simplex.im/i#qwerty");
    assert!(m.submit());
    assert_eq!(m.outbox, [Cmd::Connect(LINK.into())]);
    assert_eq!((m.focus, m.notice.as_str()), (focus, CONNECTING), "the line keeps its place");
    m.outbox.clear();
    m.compose = String::from("/connect see you at five");
    m.submit();
    assert!(m.outbox.is_empty(), "nothing is sent: {:?}", m.outbox);
    assert_eq!(m.notice, NOT_A_LINK);
}

#[test]
fn the_words_of_a_link_given_and_of_no_relay_name_only_what_was_seen() {
    use crate::model::route::NO_ROUTE;
    use crate::model::says::CONNECTING;
    // Given before the core answers, on either route setup chose.
    assert!(CONNECTING.starts_with("the link goes to SimpleX"));
    assert!(!CONNECTING.contains("Tor") && !CONNECTING.contains("Nym"));
    // A relay not reached is all errorAgent BROKER says: the route or the
    // relay, not the route alone.
    assert!(NO_ROUTE.starts_with("no SimpleX relay reached yet"));
    assert!(NO_ROUTE.contains("the network route or the relay"));
    assert!(!NO_ROUTE.contains("Tor or Nym is not carrying"));
}
