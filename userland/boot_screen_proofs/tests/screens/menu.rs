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

//! The boot menu on the display and as lines, for the keys a person presses.

use boot_screen_proofs::bootmenu::{
    navigate, opening, paint, write, Held, Nav, Shows, ENTRY_COUNT,
};
use boot_screen_proofs::display::term::lines::take;
use boot_screen_proofs::screen::{shoot, Shot};
use boot_screen_proofs::security::SecurityContext;

use crate::modes::{MODES, PAD};
use crate::png::save;

pub fn machine() -> SecurityContext {
    SecurityContext {
        secure_boot_enabled: true,
        platform_key_present: true,
        signature_database_valid: true,
        hardware_rng_available: true,
        ed25519_health_ok: true,
        blake3_health_ok: true,
        production_keys_loaded: true,
        key_count: 2,
        measured_boot_active: true,
        tpm_counter_ok: true,
        umip_available: Some(true),
    }
}

pub fn changed(a: &Shot, b: &Shot) -> usize {
    a.px.iter().zip(&b.px).filter(|(p, q)| (*p ^ *q) & 0x00FF_FFFF != 0).count()
}

fn menu(w: u32, h: u32, s: Shows) -> Shot {
    shoot(w, h, PAD, || paint(&machine(), s))
}

#[test]
fn every_entry_draws_a_frame_of_its_own() {
    for (w, h) in MODES {
        let mut last = menu(w, h, Shows { sel: ENTRY_COUNT - 1, ..opening() });
        for sel in 0..ENTRY_COUNT {
            let shot = menu(w, h, Shows { sel, ..opening() });
            save(&format!("menu_{sel}"), &shot);
            assert!(changed(&last, &shot) > 0, "{w}x{h}: entry {sel} looks like the one before");
            last = shot;
        }
    }
}

/// Only what changed is written, and the display ends as if it was all drawn.
#[test]
fn a_menu_drawn_over_the_last_is_the_menu_drawn_whole() {
    let sec = machine();
    let end = Shows { sel: 3, left: 7, ..opening() };
    for (w, h) in MODES {
        let over = shoot(w, h, PAD, || {
            paint(&sec, opening());
            for sel in [1, 6, 7, 2, 3] {
                paint(&sec, Shows { sel, ..opening() });
            }
            paint(&sec, end);
        });
        assert_eq!(changed(&over, &menu(w, h, end)), 0, "{w}x{h}");
    }
}

#[test]
fn a_tick_changes_only_the_line_at_the_foot() {
    for (w, h) in MODES {
        let (a, b) = (menu(w, h, opening()), menu(w, h, Shows { left: 9, ..opening() }));
        let top = (0..h).find(|&y| (0..w).any(|x| a.at(x, y) != b.at(x, y))).expect("a change");
        assert!(top > h * 4 / 5, "{w}x{h}: a tick changed row {top}");
    }
}

#[test]
fn decoded_keys_move_the_selection_and_only_enter_starts() {
    let last = ENTRY_COUNT - 1;
    for (key, from, to) in [
        (Nav::Down, last, (0, false)),
        (Nav::Up, 0, (last, false)),
        (Nav::First, last, (0, false)),
        (Nav::Last, 0, (last, false)),
        (Nav::Jump(1), 0, (1, false)),
        (Nav::Jump(ENTRY_COUNT), 0, (0, false)),
        (Nav::Enter, last, (last, true)),
        (Nav::Detail, 2, (2, false)),
        (Nav::Stop, last, (last, false)),
        (Nav::None, last, (last, false)),
    ] {
        assert_eq!(navigate(from, key), Some(to));
    }
    assert_eq!(navigate(ENTRY_COUNT, Nav::Enter), None);
}

#[test]
fn the_lines_say_what_a_bare_machine_lacks() {
    let bare = SecurityContext::new();
    write(&bare, Shows { sel: 1, ..opening() });
    let lines = take();
    let hardened = lines.iter().find(|l| l.contains("Hardened")).expect("its line");
    assert!(hardened.contains("refused here") && hardened.contains("TPM 2.0"), "{hardened}");
    write(&machine(), Shows { sel: 1, ..opening() });
    assert!(!take().iter().any(|l| l.contains("refused here")));
}

#[test]
fn framebuffer_masks_count_distinct_bits() {
    use boot_screen_proofs::display::gop::mask_bits;

    assert_eq!(mask_bits(0xf800, 0x07e0, 0x001f, 0), 16);
    assert_eq!(mask_bits(0xff, 0xff, 0xff, 0), 8);
}

/// Standard under a saved Hardened policy is checked as Hardened: the menu
/// calls it ready only where that check would pass, and says what to press.
#[test]
fn a_saved_hardened_policy_counts_for_the_standard_entry() {
    let setup = Held { raised: true, ..Held::default() };
    let bare = SecurityContext { secure_boot_enabled: false, ..machine() };
    let line = |sec: &SecurityContext, setup| {
        write(sec, Shows { sel: 0, setup, ..opening() });
        let lines = take();
        assert_eq!(lines.iter().any(|l| l.contains("K changes it")), setup.raised);
        lines.iter().find(|l| l.contains("Standard")).expect("its line").clone()
    };
    assert!(!line(&bare, Held::default()).contains("refused here"));
    let refused = line(&bare, setup);
    assert!(refused.contains("refused here") && refused.contains("Secure Boot"), "{refused}");
    assert!(!line(&machine(), setup).contains("refused here"));
}

#[test]
fn the_install_entry_says_it_writes_while_nothing_is_kept() {
    let setup = Held { keeps_nothing: true, ..Held::default() };
    write(&machine(), Shows { sel: 5, setup, ..opening() });
    assert!(take().iter().any(|l| l.contains("also while kernel setup keeps nothing")));
}

/// Hardened and Air-Gapped stop where the TPM keeps no rollback floor, so
/// the menu says it before, also for Standard under a saved Hardened policy.
#[test]
fn a_missing_floor_is_named_at_the_entries_that_stop_on_it() {
    let refused = |setup| {
        write(&machine(), Shows { sel: 0, setup, ..opening() });
        let lines = take();
        let of = |name: &str| {
            let line = lines.iter().find(|l| l.contains(name)).expect("its line");
            line.contains("refused here") && line.contains("rollback floor")
        };
        ["Standard", "Hardened", "Safe Mode", "Air-Gapped"].map(of)
    };
    let bare = Held { no_floor: true, ..Held::default() };
    assert_eq!(refused(bare), [false, true, false, true]);
    assert_eq!(refused(Held { raised: true, ..bare }), [true, true, false, true]);
    assert_eq!(refused(Held { raised: true, ..Held::default() }), [false; 4]);
}
