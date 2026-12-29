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

//! Files on the right half of the screen, as it opens beside the Terminal:
//! the content area a half gives the window on a 1366x768, a 1080p and a
//! 2160p screen, with no dock band, at every screen the whole window's
//! goldens draw. Its least size fits each half, so it asks for one. On each
//! the info panel gives its strip to the listing, and the control strip,
//! every control in it, stands clear of the back and forward buttons.

use files_screen_proofs::fm::header_layout::tool_slots;
use files_screen_proofs::fm::header_nav::nav_right;
use files_screen_proofs::fm::layout::info_shown;
use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::manifest::LEAST;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;

use crate::golden::check;
use crate::shot::Shot;
use crate::states;

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn() -> State);

const STATES: [Drawn; 8] = [
    ("files_half_01_home", states::home),
    ("files_half_02_list", states::documents_list),
    ("files_half_03_grid", states::root_grid),
    ("files_half_04_store_silent", states::store_silent),
    ("files_half_05_new_folder", states::new_folder),
    ("files_half_06_help", states::help),
    ("files_half_07_kept_and_shut", states::kept_and_shut),
    ("files_half_08_keep_asked", states::keep_asked),
];

/// The screens a half is drawn on.
pub const SCREENS: [(u32, u32); 3] = [(1366, 768), (1920, 1080), (3840, 2160)];

/// The content area of a window on the right half of a `dw` by `dh` screen.
pub fn half_content(dw: u32, dh: u32) -> (u32, u32) {
    learn_display(dw, dh);
    let q = quarters_for(dw, dh);
    let (_, _, w, h) = half(Side::Right, work_area(dw, dh, 0), q);
    let c = content_rect_at(w, h, false, q);
    (c.w, c.h)
}

fn shot((dw, dh): (u32, u32), state: fn() -> State) -> Shot {
    let (w, h) = half_content(dw, dh);
    let mut s = state();
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

#[test]
fn files_on_a_half_matches_its_goldens() {
    for screen in SCREENS {
        let (dw, dh) = screen;
        let (w, h) = half_content(dw, dh);
        assert!(takes_half(named_least(LEAST, dw, dh), dw, dh, 0), "{dw}x{dh}: no half");
        assert!(!info_shown(w), "{dw}x{dh}: the info panel in a half {w} wide");
        let mut s = states::documents_list();
        (s.win_w, s.win_h) = (w, h);
        let slots = tool_slots(&s);
        assert_eq!(slots.len(), 6, "{dw}x{dh}: a control left out");
        assert!(slots[0].x > nav_right(), "{dw}x{dh}: the strip over the back button");
        for (name, state) in STATES {
            check(name, &shot(screen, state));
        }
        for steps in [1, 7] {
            keep_named(screen, steps);
            signs_whole(screen, steps);
            status_whole(screen, steps);
        }
    }
    keep_not_offered_cut();
}

/// The Editor's request to keep a file, at `steps` of Text size: the footer
/// names the file whole, its lines inside the band and its buttons under
/// them, or it does not offer the yes.
fn keep_named(screen: (u32, u32), steps: u8) {
    use files_screen_proofs::fm::layout::{font, FOOT_PX};
    use files_screen_proofs::fm::pick::Act;
    use files_screen_proofs::fm::pick_foot::{foot, offers};
    use nonos_toolkit::font::ttf::line_height;
    use nonos_toolkit::ttf::text_scale::set_steps;
    use nonos_toolkit::widgets::text;
    let (w, h) = half_content(screen.0, screen.1);
    set_steps(steps);
    let mut s = states::keep_asked();
    (s.win_w, s.win_h) = (w, h);
    let at = format!("{screen:?} at text step {steps}");
    let f = foot(&s, w, h).expect("the footer of the question");
    let named = f.lines.concat().contains("/Documents/notes.md");
    assert!(named || !offers(&s, Act::KeepFile), "{at}: keep offered, the file not named");
    let (size, end) = (font(FOOT_PX), w - files_screen_proofs::fm::layout::metrics().pad_x);
    let bottom = f.y + f.lines.len() as u32 * line_height(size).max(0) as u32;
    for line in &f.lines {
        assert!(f.x + text::width(line, size) <= end, "{at}: {line:?} runs past the band");
    }
    let left = files_screen_proofs::fm::layout::metrics().sidebar_w;
    for (_, r) in &f.buttons {
        assert!(r.x >= left && r.x + r.w <= w, "{at}: a button out of the band");
        assert!(
            r.y + r.h <= h && (f.lines.len() == 1 || r.y >= bottom),
            "{at}: a button on the words"
        );
    }
    if steps == 1 {
        assert!(offers(&s, Act::KeepFile), "{at}: the usual size offers no keep");
    }
    set_steps(1);
}

/// A window too low for the question's words whole: they are cut, and
/// neither the button nor Enter keeps the file.
fn keep_not_offered_cut() {
    use files_screen_proofs::fm::pick::{key, Act};
    use files_screen_proofs::fm::pick_foot::{foot, offers};
    use nonos_app_skeleton::{InputEvent, InputKind, KEY_ENTER};
    use nonos_toolkit::ttf::text_scale::set_steps;
    let (w, h) = (half_content(1366, 768).0, 150);
    set_steps(7);
    let mut s = states::keep_asked();
    (s.win_w, s.win_h) = (w, h);
    let f = foot(&s, w, h).expect("the footer of the question");
    let enter = InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code: KEY_ENTER,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    assert_eq!(key(&s, &enter), Some(Act::KeepFile), "Enter asks to keep");
    assert!(!offers(&s, Act::KeepFile), "keep offered with the words cut");
    assert!(f.buttons.iter().all(|(a, _)| *a != Act::KeepFile), "the keep button is drawn");
    set_steps(1);
}

/// What a power off does to each file, as its row says it, is never cut:
/// in a narrow column the row says it in fewer words.
fn signs_whole(screen: (u32, u32), steps: u8) {
    use files_screen_proofs::fm::keep::Sign;
    use nonos_toolkit::text::watch::{take, Kind};
    use nonos_toolkit::ttf::text_scale::set_steps;
    set_steps(steps);
    take();
    shot(screen, states::kept_and_shut);
    let said = [Sign::Kept, Sign::Older, Sign::Gone].map(|s| [s.words(), s.short()]).concat();
    for (kind, run) in take() {
        let cut = matches!(kind, Kind::Ellipsis | Kind::Cut);
        let sign = said.iter().any(|w| w.starts_with(run.trim_end_matches('…')));
        assert!(!(cut && sign), "{screen:?} at text step {steps}: {run:?} cut in a row");
    }
    set_steps(1);
}

/// The footer's status on a start that keeps nothing is read whole: in its
/// own words where they fit, else in fewer, never cut or run off the window.
fn status_whole(screen: (u32, u32), steps: u8) {
    use nonos_toolkit::text::watch::take;
    use nonos_toolkit::ttf::text_scale::set_steps;
    set_steps(steps);
    take();
    shot(screen, states::kept_and_shut);
    for (kind, run) in take() {
        let shut = run.starts_with("Keeping is shut");
        assert!(!shut, "{screen:?} at text step {steps}: {run:?} is {kind:?}");
    }
    set_steps(1);
}
