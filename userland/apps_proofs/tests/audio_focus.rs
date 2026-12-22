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

//! Tab reaches every control Music shows but the sliders, each once, and
//! comes round to the first; Shift+Tab walks the same way back; and Enter,
//! a click at the middle of the focused box, lands on the focused control.

use apps_proofs::audio_check::windows;
use apps_proofs::audio_ui::shown::{target_at, Shown};
use apps_proofs::audio_ui::target::{Key, Target};
use apps_proofs::audio_ui::view::View;
use apps_proofs::audio_ui::{geometry, screen, shown, target, targets, view};
use nonos_toolkit::design::scale::set_scale;

#[path = "../../capsule_audio_player/src/ui/focus.rs"]
mod focus;

fn slider(t: Target) -> bool {
    matches!(t, Target::Bar(Key::Seek | Key::Volume) | Target::Rail(Key::Seek | Key::Volume))
        || t == Target::Volume
}

fn tab_round(s: &Shown, back: bool) -> Vec<Target> {
    let n = focus::walk(s).len();
    let mut at = None;
    let seen: Vec<Target> = (0..n)
        .map(|_| {
            at = focus::step(s, at, back);
            at.unwrap()
        })
        .collect();
    assert_eq!(focus::step(s, at, back), seen.first().copied(), "{:?} comes round", s.view);
    seen
}

fn tab_reaches_each_control_once_and_comes_round(q: u32) {
    for s in windows() {
        let ahead = tab_round(&s, false);
        for (i, t) in ahead.iter().enumerate() {
            assert!(!ahead[i + 1..].contains(t), "q={q}: {t:?} once in {:?}", s.view);
        }
        for (t, _) in targets::targets(&s) {
            assert_eq!(ahead.contains(&t), !slider(t), "q={q}: {t:?} in {:?}", s.view);
        }
        if s.view == View::Library {
            assert!(ahead.contains(&Target::Tab(0)), "q={q}: the tabs are reached");
        }
        let mut back = tab_round(&s, true);
        back.reverse();
        assert_eq!(back, ahead, "q={q}: Shift+Tab walks back in {:?}", s.view);
    }
}

fn enter_lands_on_the_focused_control(q: u32) {
    for s in windows() {
        for (t, r) in focus::walk(&s) {
            let p = focus::placed(&s, Some(t)).map(|p| (p.x, p.y, p.w, p.h));
            assert_eq!(p, Some((r.x, r.y, r.w, r.h)), "q={q}: {t:?} is drawn where it is walked");
            assert_eq!(target_at(&s, r.cx(), r.cy()), Some(t), "q={q}: {t:?} in {:?}", s.view);
        }
        assert!(focus::placed(&s, Some(Target::Fetch(99, 0))).is_none(), "q={q}");
        assert!(focus::placed(&s, None).is_none(), "q={q}");
    }
}

/// One test, as the display scale is one setting the threads share.
#[test]
fn the_focus_walks_every_control_at_every_scale() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        tab_reaches_each_control_once_and_comes_round(q);
        enter_lands_on_the_focused_control(q);
    }
    set_scale(4);
}
