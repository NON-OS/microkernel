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

//! How a VRAM driver reads the answer of `MkConsentBand` and keeps the strip.

use super::{answer, Answer, Heed, Strip};
use nonos_gfx_wire::Rect;

#[test]
fn show_and_clear_carry_their_top_row() {
    assert_eq!(answer((1 << 32) | 1004, 1080), Answer::Show { top: 1004 });
    assert_eq!(answer((2 << 32) | 2008, 2160), Answer::Clear { top: 2008 });
}

#[test]
fn a_refusal_or_nothing_new_changes_nothing() {
    for r in [0, -1, -13, -22, i64::MIN] {
        assert_eq!(answer(r, 1080), Answer::Unchanged, "{r}");
    }
}

#[test]
fn a_top_off_the_screen_or_a_strip_too_tall_is_no_answer() {
    assert_eq!(answer((1 << 32) | 1080, 1080), Answer::Unchanged);
    assert_eq!(answer((1 << 32) | 900, 1080), Answer::Unchanged);
    assert_eq!(answer((3 << 32) | 1004, 1080), Answer::Unchanged);
}

#[test]
fn show_lays_and_clear_restores_what_the_strip_covered() {
    let mut s = Strip::new(1920, 1080);
    assert_eq!(s.heed(Answer::Show { top: 1004 }), Heed::Lay);
    assert_eq!(s.words(), 1920 * 76);
    let all = Rect { x: 0, y: 1004, width: 1920, height: 76 };
    assert_eq!(s.heed(Answer::Clear { top: 1004 }), Heed::Restore(all));
    assert!(!s.shown);
}

#[test]
fn a_clear_with_nothing_shown_changes_nothing() {
    let mut s = Strip::new(1920, 1080);
    assert_eq!(s.heed(Answer::Clear { top: 1004 }), Heed::Nothing);
    assert_eq!(s.heed(Answer::Unchanged), Heed::Nothing);
}

#[test]
fn a_clear_lower_than_the_strip_shown_restores_all_of_it() {
    let mut s = Strip::new(1920, 1080);
    s.heed(Answer::Show { top: 928 });
    let Heed::Restore(r) = s.heed(Answer::Clear { top: 1004 }) else { panic!("no restore") };
    assert_eq!((r.y, r.height), (928, 152));
}

#[test]
fn only_a_frame_down_to_the_strip_reaches_it() {
    let mut s = Strip::new(640, 480);
    let above = Rect { x: 0, y: 0, width: 640, height: 404 };
    let into = Rect { x: 8, y: 400, width: 8, height: 8 };
    assert!(!s.reached(&[into]), "nothing shown yet");
    s.heed(Answer::Show { top: 404 });
    assert!(!s.reached(&[above]));
    assert!(s.reached(&[above, into]));
}

#[test]
fn a_frame_is_cut_at_the_strip_shown_and_kept_whole_otherwise() {
    let mut s = Strip::new(640, 480);
    let across = Rect { x: 8, y: 400, width: 16, height: 16 };
    assert_eq!(s.clip(across), Some(across));
    s.heed(Answer::Show { top: 404 });
    assert_eq!(s.clip(across), Some(Rect { height: 4, ..across }));
    assert_eq!(s.clip(Rect { y: 404, ..across }), None);
    assert_eq!(s.clip(Rect { height: 0, y: 0, ..across }), None);
}
