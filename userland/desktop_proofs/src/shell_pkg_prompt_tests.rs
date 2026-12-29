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

//! The install prompt draws every capability bit, named as it names them,
//! uncut with no warning where `DIALOG_LINES` cuts it; a short screen warns,
//! and there neither a press nor Enter on Approve installs anything, and
//! Approve draws as a disabled Button and lights under no pointer.

use nonos_toolkit::icons::IconId;
use nonos_toolkit::paint::measure_ttf;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{Button, Dialog, Kind, Rect, State, Surface};

use super::cap_names::append;
use super::whole_prompt::{held, holds, whole};
use crate::dialog_keys::{press, Choice, DialogFocus, KEY_ENTER, KEY_ESC, KEY_TAB};
use crate::shell_layer::layer;
use crate::shell_menu_view::bounds;
use crate::shell_prompt_buttons::{APPROVE, DELETE};

/// The warning of the prompt, as `pkg_consent` words it.
const NOTE: &str = "! caps hidden - do not approve";

/// A surface that keeps the text drawn on it and paints nothing.
struct Texts(Vec<String>);
impl Surface for Texts {
    fn fill_rect(&mut self, _: u32, _: u32, _: u32, _: u32, _: u32) {}
    fn blend_rect(&mut self, _: u32, _: u32, _: u32, _: u32, _: u32) {}
    fn fill_round(&mut self, _: u32, _: u32, _: u32, _: u32, _: u32, _: u32) {}
    fn stroke_round(&mut self, _: u32, _: u32, _: u32, _: u32, _: u32, _: u32, _: u32) {}
    fn circle(&mut self, _: u32, _: u32, _: u32, _: u32) {}
    fn text_ttf(&mut self, x: i32, _: i32, text: &str, _: u32, px: f32) -> i32 {
        self.0.push(text.to_string());
        x + measure_ttf(text, px)
    }
    fn icon(&mut self, _: IconId, _: u32, _: u32, _: u32, _: u32) {}
}

/// The body `pkg_consent` words for a package granted every bit.
fn body() -> String {
    let mut caps = Vec::new();
    append(u64::MAX, &mut caps);
    let tail = String::from_utf8(caps).unwrap();
    format!("gui_demo from com.example.gui_demo, Publisher-signed. Caps: {tail}")
}

/// The body lines the prompt draws in `at`, and whether it warns.
fn drawn(body: &str, at: Rect) -> (Vec<String>, bool) {
    let mut texts = Texts(Vec::new());
    let d = Dialog::new("Install package?").body(body).buttons(&APPROVE);
    whole(d, NOTE, at).draw(&mut texts, at);
    let (warns, all) = (texts.0.iter().any(|t| t == NOTE), texts.0.len());
    let n = all - APPROVE.len() - usize::from(warns);
    (texts.0[1..n].to_vec(), warns)
}

pub(crate) fn pkg_prompt_shows_the_whole_list(tag: &str, w: u32, h: u32) {
    let (body, screen) = (body(), bounds(w, h));
    let (lines, warns) = drawn(&body, screen);
    assert!(!warns && lines.join(" ") == body, "{tag}: {lines:?}");
    let five = Dialog::new("Install package?").body(&body).buttons(&APPROVE);
    assert!(five.cut(screen), "{tag}: the list fits `DIALOG_LINES`");
    let short = bounds(w, five.body_lines(u32::MAX).size().1 * 3 / 4);
    let (lines, warns) = drawn(&body, short);
    let cut = lines.last().is_some_and(|l| l.ends_with('…'));
    assert!(warns && cut, "{tag}: a short screen warns not over {lines:?}");
}

/// A point of the prompt drawn as `d` in `at` that a press on button `b`
/// lands on, searched from the foot of the panel, where the buttons sit.
fn on(d: &Dialog, at: Rect, b: usize) -> (i32, i32) {
    let (p, step) = (d.panel(at), |r: core::ops::Range<u32>| r.step_by(2).map(|v| v as i32));
    let row = |y: i32| step(p.x..p.x + p.w).find(|&x| d.hit(at, x, y) == Some(b)).map(|x| (x, y));
    step(p.y..p.y + p.h).rev().find_map(row).expect("the button is drawn")
}

/// `draw` painted into a `w` by `h` buffer of the panel `surface`.
fn pixels(w: u32, h: u32, draw: impl FnOnce(&mut nonos_toolkit::paint::PaintBuffer)) -> Vec<u32> {
    let mut words = vec![roles().surface.argb(); (w * h) as usize];
    // SAFETY: `words` is this test Vec of at least stride by height
    // words, mutably held and read by nothing else while the layer draws.
    draw(&mut unsafe { layer(words.as_mut_ptr() as u64, w * 4, w, h) });
    words
}

/// The box `d` hits as button `b` in `at`, grown out from a point of it.
fn hit_box(d: &Dialog, at: Rect, b: usize) -> Rect {
    let (x, y) = on(d, at, b);
    let edge = |from: i32, by: i32, on: &dyn Fn(i32) -> bool| {
        (1..).map(|k| from + by * k).find(|&v| !on(v)).unwrap() - by
    };
    let (across, down) = (|v| d.hit(at, v, y) == Some(b), |v| d.hit(at, x, v) == Some(b));
    let (l, r) = (edge(x, -1, &across), edge(x, 1, &across));
    let (t, u) = (edge(y, -1, &down), edge(y, 1, &down));
    Rect { x: l as u32, y: t as u32, w: (r - l + 1) as u32, h: (u - t + 1) as u32 }
}

/// What `seen`, the dialog as the shell draws it, paints in `r`, and what
/// a disabled Approve Button paints there over the panel.
fn approve(seen: Dialog, at: Rect, r: Rect) -> (Vec<u32>, Vec<u32>) {
    let (w, h) = (at.x + at.w, at.y + at.h);
    let screen = pixels(w, h, |fb| seen.draw(fb, at));
    let rows = (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y)));
    let drawn = rows.map(|(x, y)| screen[(y * w + x) as usize]).collect();
    let off = State { disabled: true, ..State::default() };
    let button = Button::new(APPROVE[0].0).kind(Kind::Primary).state(off);
    let own = pixels(r.w, r.h, |fb| button.draw(fb, Rect { x: 0, y: 0, ..r }));
    (drawn, own)
}

/// On the cut screen Approve draws as a disabled Button and `hit` on the
/// drawn dialog passes over it; on the full screen it draws as before.
fn approve_looks_held(tag: &str, d: Dialog, at: Rect, cut: bool) {
    let (seen, r, (x, y)) = (held(d, at), hit_box(&d, at, 0), on(&d, at, 0));
    let (drawn, own) = approve(seen, at, r);
    assert_eq!(drawn == own, cut, "{tag} {at:?}: Approve drawn disabled in {r:?}");
    assert_eq!(seen.hit(at, x, y), (!cut).then_some(0), "{tag} {at:?}: Approve hit");
    let (w, h) = (at.x + at.w, at.y + at.h);
    let same = pixels(w, h, |fb| seen.draw(fb, at)) == pixels(w, h, |fb| d.draw(fb, at));
    assert_eq!(same, !cut, "{tag} {at:?}: held changes the drawing");
}

pub(crate) fn pkg_prompt_holds_approve_while_cut(tag: &str, w: u32, h: u32) {
    let body = body();
    let tall = Dialog::new("Install package?").body(&body).buttons(&APPROVE);
    let short = bounds(w, tall.body_lines(u32::MAX).size().1 * 3 / 4);
    for (at, held) in [(bounds(w, h), false), (short, true)] {
        let d = whole(Dialog::new("Install package?").body(&body).buttons(&APPROVE), NOTE, at);
        let cut = d.cut(at);
        assert_eq!(cut, held, "{tag} {at:?}: cut");
        let act = if held { None } else { Some(Choice::Act) };
        let ((ax, ay), (cx, cy)) = (on(&d, at, 0), on(&d, at, 1));
        assert_eq!(press(d.hit(at, ax, ay), cut), act, "{tag} {at:?}: a press on Approve");
        let cancel = press(d.hit(at, cx, cy), cut);
        assert_eq!(cancel, Some(Choice::Leave), "{tag} {at:?}: a press on Cancel");
        assert_eq!(press(None, cut), Some(Choice::Leave), "{tag} {at:?}: a press off it");
        let mut f = DialogFocus::new();
        assert_eq!(f.focused(), Choice::Leave, "{tag} {at:?}: opens on Cancel");
        assert_eq!(f.key_held(KEY_ENTER, cut), Some(Choice::Leave), "{tag} {at:?}: Enter");
        assert_eq!(f.key_held(KEY_TAB, cut), None, "{tag} {at:?}: Tab answers");
        assert_eq!(f.key_held(KEY_ENTER, cut), act, "{tag} {at:?}: Enter on Approve");
        assert_eq!(f.key_held(KEY_ESC, cut), Some(Choice::Leave), "{tag} {at:?}: Esc");
        approve_looks_held(tag, d, at, cut);
    }
}

/// The prompts that name what they act on: the app a launch asks for, the
/// item a delete removes. At the usual and the largest Text size, a prompt
/// that draws every word offers its yes; one that leaves a word of the name
/// out, in its title or its body, holds the yes and says so.
pub(crate) fn named_prompts_hold_while_cut(tag: &str, w: u32, h: u32) {
    use nonos_toolkit::ttf::text_scale::set_steps;
    const LAUNCH: &str = "Launch third-party app?";
    let app =
        "com.example.a_third_party_app_with_a_long_name: Its signature is checked as it loads.";
    let long = format!("Delete \"{}.tar\"?", "quarterly-report-final-".repeat(6));
    for steps in [1, 7] {
        set_steps(steps);
        let screen = bounds(w, h);
        let cases = [
            (Dialog::new(LAUNCH).body(app).buttons(&APPROVE), true),
            (Dialog::new("Delete \"notes.md\"?").body("It is removed.").buttons(&DELETE), true),
            (Dialog::new(&long).body("It is removed.").buttons(&DELETE), false),
        ];
        for (i, (d, fits)) in cases.into_iter().enumerate() {
            let at = format!("{tag} step {steps}, prompt {i}");
            let d = whole(d, NOTE, screen);
            let cut = holds(&d, screen);
            if fits {
                assert!(!cut, "{at}: a name that fits the screen is held");
            }
            let (x, y) = on(&d, screen, 0);
            let seen = held(d, screen);
            assert_eq!(seen.hit(screen, x, y), (!cut).then_some(0), "{at}: the yes and the cut");
            assert_eq!(
                press(d.hit(screen, x, y), cut).is_some_and(|c| c == Choice::Act),
                !cut,
                "{at}"
            );
        }
        let d = whole(Dialog::new(&long).body("It is removed.").buttons(&DELETE), NOTE, screen);
        assert!(holds(&d, screen), "{tag} step {steps}: a name of {} chars fits", long.len());
    }
    set_steps(1);
}

/// Each prompt that names what it acts on is one that must be read whole.
#[test]
fn every_prompt_that_names_what_it_acts_on_is_read_whole() {
    let named = [
        include_str!("../../capsule_desktop_shell/src/render/consent.rs"),
        include_str!("../../capsule_desktop_shell/src/render/delete_prompt.rs"),
        include_str!("../../capsule_desktop_shell/src/render/pkg_consent.rs"),
        include_str!("../../capsule_desktop_shell/src/render/trust_prompt.rs"),
        include_str!("../../capsule_desktop_shell/src/render/review_prompt.rs"),
    ];
    for source in named {
        assert!(source.contains("warn_cut: Some("), "a naming prompt is not read whole");
    }
}
