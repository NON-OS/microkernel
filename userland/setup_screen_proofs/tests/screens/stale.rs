// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What a step said of a key or a join is gone, or says of what it was, once
//! the person has gone on; and a network is said to be remembered only when
//! it is or can be.

use nonos_wifi_client::SavedError;
use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::render::screens::{network_lines::describe, on_key, review_lines};
use setup_screen_proofs::server::order::{HOST, LOCK, NAME, NETWORK, REVIEW};
use setup_screen_proofs::server::step::{K_ENTER, K_ESC};
use setup_screen_proofs::state::Context;

use crate::filled::{answered, heard, keys, refused};
use crate::steps::frame;

fn with(step: u8, look: impl FnOnce(&mut Context)) {
    let _ = frame(step, 1280, 720, look);
}

#[test]
fn a_refused_key_is_not_brought_up_again() {
    let shown = |step, last: u32| {
        let left = |text| {
            frame(step, 1280, 720, |c| {
                keys(c, text);
                let _ = on_key(c, last);
            })
        };
        assert!(left("abc!").px == left("abc").px, "step {step} after {last:#x}");
    };
    for leave in [K_ESC, K_ENTER] {
        shown(NAME, leave);
        shown(HOST, leave);
    }
    with(LOCK, |c| {
        keys(c, "short\r");
        assert!(c.lock.refused.is_some());
        let _ = on_key(c, K_ESC);
        assert!(c.lock.refused.is_none());
    });
}

/// The review left and opened again names no refusal until Enter.
#[test]
fn a_finish_left_is_not_a_finish_refused() {
    with(REVIEW, |c| {
        answered(c);
        refused(c, 1);
        let _ = on_key(c, K_ESC);
        assert!(!c.unsaved_told);
    });
}

fn lines(c: &Context) -> Vec<String> {
    let mut out = Vec::new();
    describe(c, &mut |s, _, _| out.push(s.iter().map(|&b| char::from(b)).collect()));
    out
}

/// The answer to a join names its network, with another one highlighted.
#[test]
fn the_answer_to_a_join_names_its_network() {
    with(NETWORK, |c| {
        heard(c);
        (c.net.tried, c.net.sel) = (c.net.nets[0], 4);
        c.net.result = Some(-6);
        let why = "Harbour: The handshake did not finish; check the passphrase";
        assert!(lines(c).iter().any(|l| l == why));
        c.net.result = Some(0);
        assert!(lines(c).iter().any(|l| l == "Joined Harbour."));
    });
}

/// Only a network whose passphrase is still held can be saved: never an
/// open one, nor one joined before the review last finished.
#[test]
fn only_a_network_that_can_be_kept_is_said_to_be() {
    with(NETWORK, |c| {
        heard(c);
        (c.mode_confirmed, c.net.remember) = (INSTALL, true);
        let says = |c: &Context, what: &str| lines(c).iter().any(|l| l.contains(what));
        let review = |c: &Context| review_lines::net_line(c);
        assert!(says(c, "will be remembered"), "the one joined next");
        c.net.typing = true;
        assert!(!says(c, "R: "), "R is a letter of the passphrase");
        c.net.typing = false;
        for (net, held) in [(1, 0), (0, 0)] {
            (c.net.joined, c.net.pass_len) = (Some(c.net.nets[net]), held);
            assert!(says(c, "for this boot only") && !says(c, "remembered"));
            assert_eq!(review(c), b"For this boot only.");
        }
        c.net.pass_len = 12;
        assert!(says(c, "will be remembered"));
        assert!(review(c).starts_with(b"Will be remembered"));
        (c.net.pass_len, c.net.kept) = (0, true);
        assert!(says(c, "Remembered on") && review(c).starts_with(b"Remembered on"));
    });
}

/// Why it was not is said on the review, once Enter was pressed.
#[test]
fn a_network_not_remembered_is_named() {
    let review = |unkept| {
        frame(REVIEW, 1280, 720, |c| {
            answered(c);
            (c.unsaved_told, c.net.unkept) = (true, unkept);
        })
    };
    assert!(review(None).px != review(Some(SavedError::NoTpm)).px);
}
