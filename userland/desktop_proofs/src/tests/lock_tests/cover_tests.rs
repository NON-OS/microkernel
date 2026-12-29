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

//! The cover over every output: the curtain is the whole canvas, and each
//! output has its own clock and field inside it, where alone the pointer is
//! drawn while locked.

use crate::shell_lock::geometry::{card, fields, inside, places, prompt};

/// Outputs as the compositor lays them out extended (OUTPUT_RECTS):
/// left to right, each its own height.
fn extended(sizes: &[(u32, u32)]) -> Vec<(u32, u32, u32, u32)> {
    let mut x = 0;
    sizes
        .iter()
        .map(|&(w, h)| {
            let r = (x, 0, w, h);
            x += w;
            r
        })
        .collect()
}

fn within(inner: (u32, u32, u32, u32), outer: (u32, u32, u32, u32)) -> bool {
    inner.0 >= outer.0
        && inner.1 >= outer.1
        && inner.0 + inner.2 <= outer.0 + outer.2
        && inner.1 + inner.3 <= outer.1 + outer.3
}

#[test]
fn each_output_has_its_field_and_clock_inside_it() {
    for u in [1, 2] {
        let outs = extended(&[(1920, 1080), (2560, 1440), (1280, 1024), (1366, 768)]);
        let canvas = (0, 0, outs.iter().map(|o| o.2).sum::<u32>(), 1440);
        for &o in &outs {
            let p = places(o, u);
            assert!(within(p.field, o), "field {:?} outside {o:?}", p.field);
            assert!(p.time_y >= o.1 && p.time_y < p.date_y && p.date_y < p.field.1);
            assert!(p.note_y <= o.1 + o.3);
            assert!(within(o, canvas), "the curtain, the whole canvas, covers {o:?}");
        }
        let f = fields(&outs, u);
        assert_eq!(f.len(), outs.len(), "one field an output");
        for (field, o) in f.iter().zip(&outs) {
            assert!(within(*field, *o));
        }
    }
}

#[test]
fn mirrored_or_one_output_is_one_field_in_the_middle() {
    let p = places((0, 0, 1920, 1080), 1);
    assert_eq!(p.field, (750, 518, 420, 44));
    assert!(inside(p.field, 960, 540));
    assert!(!inside(p.field, 10, 10));
}

#[test]
fn a_small_output_still_holds_its_field() {
    for o in [(0, 0, 320, 240), (0, 0, 64, 48), (100, 0, 1, 1)] {
        let p = places(o, 2);
        assert!(within(p.field, o), "{:?} in {o:?}", p.field);
    }
}

#[test]
fn the_prompt_sits_inside_the_first_output() {
    for o in [(0, 0, 1920, 1080), (0, 0, 800, 600), (1920, 0, 2560, 1440)] {
        let p = prompt(o, 1);
        assert!(within(p.panel, o));
        for r in [p.field, p.primary, p.secondary] {
            assert!(within(r, p.panel), "{r:?} in {:?}", p.panel);
        }
        assert!(p.primary.0 + p.primary.2 <= p.secondary.0, "the two buttons apart");
    }
}

/// The lock coming and going is said on serial, after the router is told,
/// and the line says nothing of what was typed.
#[test]
fn the_lock_coming_and_going_is_said_on_serial() {
    let words = include_str!("../../../../capsule_desktop_shell/src/state/lock/words.rs");
    assert!(words.contains(r#"UP_LINE: &[u8] = b"[SHELL] lock screen up\n";"#));
    assert!(words.contains(r#"UNLOCKED_LINE: &[u8] = b"[SHELL] lock screen: unlocked\n";"#));
    let cover = include_str!("../../../../capsule_desktop_shell/src/server/lock/mod.rs");
    let at = cover.find("pub(crate) fn cover(").expect("cover");
    let lock = cover[at..].find("ctx.lock.screen.lock();").expect("locks");
    let told = cover[at..].find("router::tell(ctx);").expect("tells the router");
    let said = cover[at..].find("debug_line_if_held(words::UP_LINE)").expect("says it");
    assert!(lock < told && told < said);
    let check = include_str!("../../../../capsule_desktop_shell/src/server/lock/check.rs");
    let at = check.find("fn release(").expect("release");
    let told = check[at..].find("super::router::tell(ctx);").expect("lets the router go");
    let said = check[at..].find("debug_line_if_held(line)").expect("says it");
    assert!(told < said);
    assert!(check[at..].contains("words::UNLOCKED_LINE"));
}

/// Once the lock screen is drawn and the keys asked for, the shell says so,
/// so a boot that goes silent after the up line shows whether the shell got
/// through that work.
#[test]
fn the_lock_drawn_is_said_after_the_repaint_and_the_grab() {
    let words = include_str!("../../../../capsule_desktop_shell/src/state/lock/words.rs");
    assert!(words
        .contains(r#"DRAWN_LINE: &[u8] = b"[SHELL] lock screen drawn, the keys asked for\n";"#));
    let cover = include_str!("../../../../capsule_desktop_shell/src/server/lock/mod.rs");
    let at = cover.find("pub(crate) fn cover(").expect("cover");
    let body = &cover[at..at + cover[at..].find("\n}\n").expect("its end")];
    let up = body.find("words::UP_LINE").expect("the up line");
    let painted = body.find("repaint::repaint(ctx);").expect("the repaint");
    let grabbed = body.find("grabs::sync(ctx);").expect("the grab");
    let drawn = body.find("words::DRAWN_LINE").expect("the drawn line");
    assert!(up < painted && painted < grabbed && grabbed < drawn);
}

/// A wrong passphrase, the prompt that chooses one, and where the chosen one
/// is kept are said on serial too, so a boot of an installed disk can show
/// its login refused and then let in; no line says what was typed.
#[test]
fn a_refused_passphrase_and_a_chosen_one_are_said_on_serial() {
    let words = include_str!("../../../../capsule_desktop_shell/src/state/lock/words.rs");
    assert!(words.contains(r#"REFUSED_LINE: &[u8] = b"[SHELL] lock screen: refused\n";"#));
    assert!(words.contains(r#"ASKED_LINE: &[u8] = b"[SHELL] lock passphrase: asked\n";"#));
    assert!(words.contains(r#"KEPT_LINE: &[u8] = b"[SHELL] lock passphrase: kept on disk\n";"#));
    assert!(words.contains(
        r#"BOOT_ONLY_LINE: &[u8] = b"[SHELL] lock passphrase: kept for this boot only\n";"#
    ));
    let check = include_str!("../../../../capsule_desktop_shell/src/server/lock/check.rs");
    let at = check.find("fn submit(").expect("submit");
    let body = &check[at..check[at..].find("\n}\n").map(|e| at + e).expect("its end")];
    let answered = body.find("ctx.lock.screen.answered(").expect("answered");
    let released = body.find("release(ctx);").expect("a right one lets go first");
    let wrong = body.find("matches!(checked, Checked::Wrong { .. })").expect("a wrong one");
    let said = body.find("words::REFUSED_LINE").expect("says it");
    assert!(answered < released && released < wrong && wrong < said);
    let prompt = include_str!("../../../../capsule_desktop_shell/src/server/lock/prompt.rs");
    let at = prompt.find("fn open(").expect("open");
    assert!(
        prompt[at..].find("debug_line_if_held(words::ASKED_LINE)") < prompt[at..].find("fn close(")
    );
    let at = prompt.find("fn save(").expect("save");
    assert!(prompt[at..].contains("if keeping { words::CHANGED } else { words::KEPT_THIS_BOOT }"));
    assert!(prompt[at..].contains("if keeping { words::KEPT_LINE } else { words::BOOT_ONLY_LINE }"));
}

#[test]
fn the_card_holds_the_lines_of_its_output_and_stays_on_it() {
    for u in [1, 2, 3] {
        for o in [(0, 0, 1920, 1080), (1920, 0, 1280, 400), (0, 0, 320, 200), (5, 7, 1, 1)] {
            let (p, c) = (places(o, u), card(o, u, 22 * u));
            assert!(within(c, o) && within(p.field, c), "{c:?} on {o:?} at {u}");
            assert!(c.1 <= p.time_y && p.note_y <= c.1 + c.3);
        }
        let c = card((0, 0, 1920 * u, 1080 * u), u, 22 * u);
        assert!(c.2 * 3 < 1920 * u && c.3 * 2 < 1080 * u, "the picture shows round it: {c:?}");
    }
}
