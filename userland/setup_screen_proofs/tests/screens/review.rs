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

//! The review screen in the two states a plain run does not reach: answers
//! the settings service refused, named with the lock passphrase the keyring
//! did not take, and an install, where Enter opens the installer.

use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::render::screens::unsaved::{KEYBOARD, QWEN};
use setup_screen_proofs::server::order::REVIEW;

use crate::golden::check;
use crate::steps::frame;

const MODES: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

#[test]
fn review_names_what_was_not_saved() {
    for (w, h) in MODES {
        let plain = frame(REVIEW, w, h, |_| {});
        let refused = frame(REVIEW, w, h, |ctx| {
            ctx.unsaved = KEYBOARD | QWEN;
            ctx.unsaved_told = true;
            ctx.lock.failed = true;
        });
        assert!(refused.px != plain.px, "the refused answers draw at {w}x{h}");
        check("setup_14_review_refused", &refused);
    }
}

#[test]
fn review_of_an_install_says_the_installer_opens() {
    for (w, h) in MODES {
        let plain = frame(REVIEW, w, h, |_| {});
        let install = frame(REVIEW, w, h, |ctx| ctx.mode_confirmed = INSTALL);
        assert!(install.px != plain.px, "the install line draws at {w}x{h}");
        check("setup_14_review_install", &install);
    }
}

#[test]
fn review_says_a_passphrase_was_chosen_and_never_its_length() {
    use setup_screen_proofs::lock::Stage;
    for (w, h) in MODES {
        let none = frame(REVIEW, w, h, |_| {});
        let chosen = |text: &str| {
            frame(REVIEW, w, h, |ctx| {
                for ch in text.chars() {
                    let _ = ctx.lock.new.push(ch);
                }
                ctx.lock.stage = Stage::Chosen;
            })
        };
        let (short, long) = (chosen("eight ch"), chosen("a much longer passphrase than that"));
        assert!(short.px != none.px, "a chosen passphrase is said at {w}x{h}");
        assert!(short.px == long.px, "the length of the passphrase showed at {w}x{h}");
        check("setup_14_review_lock_chosen", &short);
    }
}
