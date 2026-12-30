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

//! A saved network that was not joined is said on the log in words: a
//! wrong passphrase, a hidden network that did not answer when named, and a
//! network out of range each read as what they are, and never with the
//! network's name or its passphrase.

use crate::autojoin_said::{compose, join_reason, HIDDEN_UNHEARD, LINE_MAX};

const HEAD: &[u8] = b"[NET-CORE] saved Wi-Fi network not joined: ";
const JOIN_TEXT: &str = include_str!("../../../nonos_wifi_client/src/driver/join_text.rs");

/// The driver's words for `code`, read from join_text.rs as it ships.
fn text(code: i32) -> &'static str {
    let arm = format!("        {code} => \"");
    let at = JOIN_TEXT.find(&arm).unwrap_or_else(|| panic!("no words for {code}"));
    let rest = &JOIN_TEXT[at + arm.len()..];
    &rest[..rest.find('"').expect("closed")]
}

fn said(code: i32, hidden: bool) -> String {
    let mut buf = [0u8; LINE_MAX];
    let line = compose(&mut buf, HEAD, join_reason(code, hidden, text(code)));
    String::from_utf8(line.to_vec()).expect("utf-8")
}

#[test]
fn a_wrong_passphrase_says_to_check_it() {
    assert_eq!(
        said(-6, false),
        "[NET-CORE] saved Wi-Fi network not joined: The handshake did not finish; check the passphrase\n"
    );
    assert!(said(-10, false).ends_with("WPA3: the access point did not accept the passphrase\n"));
}

#[test]
fn a_hidden_network_that_did_not_answer_says_so() {
    assert_eq!(
        said(-2, true),
        "[NET-CORE] saved Wi-Fi network not joined: The hidden network did not answer when named; \
check its name, and that it is in range\n"
    );
    // A hidden network that answered and refused is said as any other.
    assert!(said(-6, true).ends_with("check the passphrase\n"));
}

#[test]
fn a_network_out_of_range_says_it_was_not_heard() {
    assert!(said(-2, false).ends_with("The network was not heard on any channel\n"));
    assert_ne!(said(-2, false), said(-2, true));
}

#[test]
fn every_line_is_whole_and_in_words() {
    for (code, hidden) in [(-2, false), (-2, true), (-6, false), (-10, false)] {
        let line = said(code, hidden);
        assert!(line.len() <= LINE_MAX && line.matches('\n').count() == 1, "{line}");
        assert!(!line[HEAD.len()..].chars().any(|c| c.is_ascii_digit() && c != '3'), "{line}");
    }
    assert!(HEAD.len() + HIDDEN_UNHEARD.len() < LINE_MAX, "never cut");
}

const JOIN: &str = include_str!("../../../capsule_net_core/src/autojoin/join.rs");

/*
 * The line is built from the reason alone: the saved name and passphrase
 * go to the driver and nowhere else.
 */
#[test]
fn the_line_carries_neither_the_name_nor_the_passphrase() {
    assert!(JOIN.contains("join_reason(r.code, flags.hidden, join_text(r.code))"));
    for (i, l) in JOIN.lines().enumerate() {
        if l.contains("say(") || l.contains("compose(") || l.contains("why") {
            assert!(!l.contains("pass") && !l.contains("ssid"), "line {}: {l}", i + 1);
        }
    }
    // Taken from the list once, then handed to the two driver calls only.
    assert_eq!(JOIN.matches("let (ssid, pass, flags) =").count(), 1);
    assert_eq!(JOIN.matches("(ssid, pass, flags, CALL_MS)").count(), 2);
}
