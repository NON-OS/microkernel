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

//! Brightness on Appearance is shown and never set: each display's level
//! as the compositor answers it, exact to the percent, "not offered" for a
//! display without one, and no key on the row changes anything. The
//! Graphics row says plainly when no graphics card draws the desktop, and
//! no key changes it either. While the page is open each tick reads the
//! levels again, so a hundred presses of the brightness keys are each the
//! level the row shows a tick later, painted only when one moved.

use super::step_tests::two;
use crate::settings::schema::access_knob::Knob;
use crate::settings::screens::arrange::step;
use crate::settings::screens::levels::{kept_levels, levels, ANSWER_LEN};
use crate::settings::screens::percent::percent_of;
use crate::settings::screens::text::value;

fn answer(count: u32, panels: &[(u32, u32)]) -> [u8; ANSWER_LEN] {
    let mut a = [0u8; ANSWER_LEN];
    a[..4].copy_from_slice(&count.to_le_bytes());
    for (i, (id, l)) in panels.iter().enumerate().take(3) {
        a[4 + i * 8..8 + i * 8].copy_from_slice(&id.to_le_bytes());
        a[8 + i * 8..12 + i * 8].copy_from_slice(&l.to_le_bytes());
    }
    a
}

#[test]
fn each_display_shows_its_own_level() {
    let got = levels(&answer(3, &[(0x8000_0001, 40), (0x8000_0000, 100), (0x8000_0002, 255)]));
    assert_eq!(got, [Some(100), Some(40), None, None], "255 is unknown");
    let lying =
        levels(&answer(u32::MAX, &[(0x8000_0101, 5), (0x8000_0003, 101), (0x8000_0003, 7)]));
    assert_eq!(lying, [None, None, None, Some(7)], "no output past four, no level past 100");
    assert_eq!(levels(&answer(0, &[(0x8000_0000, 50)])), [None; 4], "a count of none");
}

#[test]
fn a_level_reads_exactly_and_the_row_never_changes_it() {
    for v in 0..=100u8 {
        assert_eq!(percent_of(v), format!("{v}%"));
    }
    assert_eq!(percent_of(255), "100%");
    let mut p = two();
    p.levels = [Some(60), None, None, None];
    assert_eq!(value(&p, Knob::Brightness), "60%");
    p.output = 1;
    assert_eq!(value(&p, Knob::Brightness), "not offered");
    for delta in [-64, -1, 1, 64] {
        assert!(!step(&mut p, Knob::Brightness, delta), "read only");
    }
    p.read = false;
    assert_eq!(value(&p, Knob::Brightness), "not read");
}

#[test]
fn the_graphics_row_says_when_no_graphics_card_draws_the_desktop() {
    use crate::settings::screens::text::NO_GPU;
    let mut p = two();
    p.shown.no_gpu = true;
    assert_eq!(value(&p, Knob::Graphics), NO_GPU);
    assert!(NO_GPU.starts_with("None: the processor draws"), "{NO_GPU}");
    for delta in [-1, 1] {
        assert!(!step(&mut p, Knob::Graphics, delta), "read only");
    }
    p.shown.no_gpu = false;
    assert_eq!(value(&p, Knob::Graphics), "A graphics card");
    p.read = false;
    assert_eq!(value(&p, Knob::Graphics), "not read");
}

#[test]
fn a_hundred_presses_are_each_the_level_the_row_shows_a_tick_later() {
    use crate::tick_view::reread;
    let mut p = two();
    p.levels = [Some(50), None, None, None];
    let (mut level, mut painted) = (50u32, 0);
    for i in 0..100 {
        // As desktop_screen_proofs brightness_presses moves the panel: sixty
        // up, then forty down, ten points a step.
        let was = level;
        level = if i < 60 { (level + 10).min(100) } else { level.saturating_sub(10) };
        let a = answer(1, &[(0x8000_0000, level)]);
        let moved = reread(&mut p, |p| p.levels, |p| p.levels = kept_levels(p.levels, Some(&a)));
        assert_eq!(value(&p, Knob::Brightness), format!("{level}%"), "{i}: the level now");
        assert_eq!(moved, was != level, "{i}: painted only when it moved");
        painted += moved as usize;
    }
    assert_eq!(painted, 5 + 10, "five steps up to the top, ten down; at the top, none");
    assert_eq!(level, 0);
}

#[test]
fn an_unanswered_tick_keeps_the_levels_shown() {
    let shown = [Some(30), Some(70), None, None];
    assert_eq!(kept_levels(shown, None), shown, "no answer: as they were");
    let a = answer(1, &[(0x8000_0001, 90)]);
    assert_eq!(kept_levels(shown, Some(&a)), [None, Some(90), None, None], "answered: as read");
}

/// The tick on Appearance reads the levels and nothing else, once the page
/// has read the displays, and paints only when they changed.
#[test]
fn the_appearance_tick_reads_only_the_levels() {
    let tick = include_str!("../../../../capsule_settings/src/settings/page_tick.rs");
    let arm = &tick[tick.find("Section::Appearance =>").expect("an Appearance arm")..];
    let arm = &arm[..arm.find("Section::Security").expect("the next arm")];
    assert!(arm.contains("reread(state, |s| s.screens.levels, super::screens::read::levels_now)"));
    let read = include_str!("../../../../capsule_settings/src/settings/screens/read.rs");
    let now = &read[read.find("pub fn levels_now").expect("levels_now")..];
    assert!(now.contains("if !state.screens.read {"), "not before the displays are read");
    assert!(now.contains("call(OP_DISPLAY_BRIGHTNESS"), "{now}");
    assert!(!now.contains("OP_DISPLAY_ARRANGEMENT"), "the levels alone: {now}");
    assert!(now.contains("kept_levels(state.screens.levels, got)"), "{now}");
}
