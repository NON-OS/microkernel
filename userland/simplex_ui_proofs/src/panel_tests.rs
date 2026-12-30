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

//! A link shown whole: an invitation opens the panel as the core makes it, the
//! address opens it when asked for (made first when there is none), the
//! address the window reads as it starts opens nothing, Ctrl+C copies the
//! link shown and Esc closes it. The link fits a QR code.

use crate::fixture::{ready, recorded};
use crate::model::focus::Key;
use crate::model::panel::{Panel, PanelKind, CODE_MAX};
use crate::proto::cmd::Cmd;
use crate::proto::envelope::Incoming;
use crate::proto::resp::Resp;

fn answer(m: &mut crate::model::state::Model, cmd: &str) {
    assert!(m.apply(Incoming { corr: None, resp: recorded(cmd) }));
}

#[test]
fn an_invitation_is_shown_whole_copied_and_closed() {
    let mut m = ready();
    m.outbox.clear();
    assert!(m.on_key(Key::Invite));
    assert_eq!(m.outbox, [Cmd::Invite]);
    answer(&mut m, "/_connect 1");
    let Some(Panel { kind: PanelKind::Invitation, link }) = m.panel.clone() else { panic!() };
    assert!(link.starts_with("https://smp4.simplex.im/i#"));
    assert_eq!(m.copy_text(), Some(link.as_str()));
    assert!(m.on_key(Key::Esc));
    assert_eq!(m.panel, None);
}

#[test]
fn the_address_is_made_when_asked_for_and_then_shown() {
    let mut m = ready();
    m.outbox.clear();
    assert!(m.on_key(Key::Address));
    assert_eq!(m.outbox, [Cmd::MakeAddress]);
    assert_eq!(m.panel, None, "nothing to show before the core answers");
    answer(&mut m, "/_address 1");
    assert_eq!(m.panel.as_ref().map(|p| p.kind), Some(PanelKind::Address));
    m.on_key(Key::Esc);
    m.outbox.clear();
    assert!(m.on_key(Key::Address));
    assert!(m.outbox.is_empty(), "a known address is shown, not made again");
    assert_eq!(m.panel.as_ref().map(|p| p.kind), Some(PanelKind::Address));
}

#[test]
fn the_address_read_at_the_start_opens_nothing() {
    let mut m = ready();
    let Resp::Address(link) = recorded("/_address 1") else { panic!() };
    assert!(m.apply(Incoming { corr: None, resp: Resp::Address(link.clone()) }));
    assert_eq!(m.panel, None);
    assert_eq!(m.address.as_deref(), Some(link.as_str()));
}

#[test]
fn a_link_up_to_code_max_fits_a_qr_code_and_no_longer() {
    let Resp::Invitation(short) = recorded("/_connect 1") else { panic!() };
    assert!(nonos_qr::encode(short.as_bytes(), nonos_qr::Ecc::Low).is_some());
    let at = format!("{short}{}", "x".repeat(CODE_MAX - short.len()));
    assert!(nonos_qr::encode(at.as_bytes(), nonos_qr::Ecc::Low).is_some(), "CODE_MAX fits");
    let over = format!("{at}x");
    assert!(nonos_qr::encode(over.as_bytes(), nonos_qr::Ecc::Low).is_none(), "one more does not");
}

/// A link asked for says, until it comes, what it waits on and what to do
/// when nothing comes; the link itself then takes the header.
#[test]
fn a_link_asked_for_says_what_it_waits_on_until_it_comes() {
    use crate::model::says::{INVITATION, MAKING_ADDRESS, MAKING_LINK};
    let mut m = ready();
    m.on_key(Key::Invite);
    assert_eq!(m.notice, MAKING_LINK);
    answer(&mut m, "/_connect 1");
    assert_eq!(m.notice, INVITATION);
    let mut m = ready();
    m.on_key(Key::Address);
    assert_eq!(m.notice, MAKING_ADDRESS);
    for (words, key) in [(MAKING_LINK, "Ctrl+N"), (MAKING_ADDRESS, "Ctrl+D")] {
        assert!(words.contains("relay") && words.contains("Settings"), "{words}");
        assert!(words.ends_with(&format!("press {key} again")), "{words}");
    }
}
