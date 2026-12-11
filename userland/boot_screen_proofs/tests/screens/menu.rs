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

//! The boot menu at every mode: it fits, a key press moves what is shown,
//! the countdown changes only the footer, and a frame is the same each time.

use boot_screen_proofs::bootmenu::{default_entry, step, ENTRY_COUNT};
use boot_screen_proofs::display::ink::palette::BAD;
use boot_screen_proofs::screen::Shot;
use boot_screen_proofs::security::SecurityContext;

use crate::ink::changed;
use crate::menu_frame::{assert_fits, framed, machine, menu};
use crate::modes::MODES;
use crate::png::save;

#[test]
fn the_menu_fits_every_mode() {
    let sec = machine();
    for (w, h) in MODES {
        let (shot, footer) = framed(w, h, default_entry(), 10, &sec);
        save("menu", &shot);
        assert_fits("menu", &shot, footer);
    }
}

#[test]
fn missing_umip_adds_red_without_changing_the_menu_layout() {
    let available = machine();
    let missing = SecurityContext { umip_available: Some(false), ..available.clone() };
    let red = |shot: &Shot| {
        shot.px.iter().filter(|&&pixel| pixel & 0x00FF_FFFF == BAD & 0x00FF_FFFF).count()
    };
    for (w, h) in MODES {
        let (supported, supported_footer) = framed(w, h, default_entry(), 10, &available);
        let (warning, warning_footer) = framed(w, h, default_entry(), 10, &missing);
        assert_eq!(warning_footer, supported_footer);
        assert_fits("menu, UMIP unavailable", &warning, warning_footer);
        assert!(red(&warning) > red(&supported), "{w}x{h}: UMIP must be marked red");
    }
}

#[test]
fn a_bare_platform_draws_and_fits() {
    let bare = SecurityContext::new();
    for (w, h) in MODES {
        let (shot, footer) = framed(w, h, default_entry(), 10, &bare);
        save("menu_bare_platform", &shot);
        assert_fits("menu, bare platform", &shot, footer);
    }
}

#[test]
fn every_line_fits_a_bare_platform_on_small_screens() {
    let bare = SecurityContext::new();
    for (w, h) in [(800, 600), (1024, 768)] {
        for sel in 0..ENTRY_COUNT {
            let (shot, footer) = framed(w, h, sel, 10, &bare);
            save(&format!("menu_line{sel}_bare"), &shot);
            assert_fits(&format!("menu, line {sel}, bare platform"), &shot, footer);
        }
    }
}

#[test]
fn every_line_selected_draws_differently() {
    let sec = machine();
    let (w, h) = (1920, 1080);
    let frames: Vec<Shot> = (0..ENTRY_COUNT).map(|i| menu(w, h, i, 0, &sec)).collect();
    for i in 0..ENTRY_COUNT {
        for j in i + 1..ENTRY_COUNT {
            assert!(
                changed(&frames[i], &frames[j]) > 0,
                "lines {i} and {j} selected look the same"
            );
        }
    }
}

#[test]
fn down_and_up_walk_every_line_and_wrap() {
    let mut sel = 0;
    for i in 1..=ENTRY_COUNT {
        sel = step(sel, true);
        assert_eq!(sel, i % ENTRY_COUNT);
    }
    assert_eq!(step(0, false), ENTRY_COUNT - 1);
}

#[test]
fn the_countdown_changes_only_the_footer() {
    let sec = machine();
    let (w, h) = (1920, 1080);
    let (a, b) = (menu(w, h, 0, 10, &sec), menu(w, h, 0, 3, &sec));
    assert!(changed(&a, &b) > 0, "the countdown draws");
    let footer = framed(w, h, 0, 10, &sec).1;
    let top = (0..h).find(|&y| (0..w).any(|x| a.at(x, y) != b.at(x, y))).expect("a change");
    assert!(top >= footer, "the countdown changed row {top}, above the footer at {footer}");
}

#[test]
fn a_frame_is_the_same_each_time() {
    let sec = machine();
    let (a, b) = (menu(1280, 720, 2, 7, &sec), menu(1280, 720, 2, 7, &sec));
    assert_eq!(changed(&a, &b), 0);
}
