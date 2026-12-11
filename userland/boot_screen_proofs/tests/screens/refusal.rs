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

//! The refusal card for every reason the advice tables name, and for one
//! they do not, at every mode: it fits, and each says what to do.

use boot_screen_proofs::display::boot::refusal::{advice, draw_card, KERNEL, PLATFORM, POLICY};
use boot_screen_proofs::screen::shoot;

use crate::ink::{assert_inside, ground, inked};
use crate::modes::{MODES, PAD};
use crate::png::save;

fn reasons() -> Vec<&'static [u8]> {
    let mut all: Vec<&[u8]> =
        KERNEL.iter().chain(&PLATFORM).chain(&POLICY).map(|(r, _)| *r).collect();
    all.push(b"an unforeseen reason the tables do not name");
    all
}

fn name_of(reason: &[u8]) -> String {
    let s: String =
        reason.iter().map(|&b| if b.is_ascii_alphanumeric() { b as char } else { '_' }).collect();
    s.to_ascii_lowercase()
}

#[test]
fn every_refusal_fits_every_mode() {
    for (w, h) in MODES {
        let bare = ground(w, h);
        for reason in reasons() {
            let a = advice(reason);
            let mut footer = 0;
            let shot = shoot(w, h, PAD, || footer = draw_card(&a, reason).footer_y);
            let ink = inked(&shot, &bare).expect("the card draws");
            assert_inside("refusal", &shot, ink);
            assert!(footer < h, "the footer row is on screen");
            if (w, h) == (1920, 1080) || (w, h) == (3840, 2160) {
                save(&format!("refusal_{}", name_of(reason)), &shot);
            }
        }
    }
}

#[test]
fn every_refusal_says_what_happened_and_what_to_do() {
    for reason in reasons() {
        let a = advice(reason);
        for (part, text) in [("title", a.title), ("what", a.what), ("remedy", a.remedy)] {
            assert!(!text.is_empty(), "{}: no {part}", name_of(reason));
        }
        assert!(a.what.ends_with(b"."), "{}: what is not a sentence", name_of(reason));
        assert!(a.remedy.ends_with(b"."), "{}: remedy is not a sentence", name_of(reason));
    }
}
