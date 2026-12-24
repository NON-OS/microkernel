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

//! The lock screen and the prompt that chooses its passphrase, used with the
//! keyboard alone at every text size up to the largest, on the screens a
//! person meets: every word they show reads whole where it is drawn, never
//! cut with `…` or left off, and the keys they name do what they say.
//! Its own binary, so setting the scale and the text size races no other
//! test.

use desktop_proofs::render::measure_aa::measure_aa;
use desktop_proofs::shell_lock::geometry::{
    card, places, prompt, tick_band, Grow, Unit, CARD_ABOVE,
};
use desktop_proofs::shell_lock::keys::{KEY_ENTER, KEY_ESC};
use desktop_proofs::shell_lock::{words, Choose, ChooseStep, Chosen, Purpose};
use desktop_proofs::ui_font::{line_h, px, scaled, set_scale, TITLE_PX, UI_PX};
use nonos_toolkit::font::ttf::{line_extra, text_scale};

const TIME_PX: f32 = 64.0;
/// Each screen and its display scale in quarters, as the shell takes it
/// from the short side (state/scale.rs).
const SCREENS: [(u32, (u32, u32, u32, u32)); 4] = [
    (4, (0, 0, 1366, 768)),
    (5, (0, 0, 1920, 1080)),
    (6, (0, 0, 2560, 1440)),
    (8, (0, 0, 3840, 2160)),
];
/// The margin of a dialog's text (render/dialog_kit.rs), and the padding of
/// a field's hint and of a button's label each side.
const MARGIN: u32 = 20;
const FIELD_PAD: u32 = 14;
const LABEL_PAD: u32 = 4;

fn unit() -> Unit {
    let grow = |size: f32| line_extra(scaled(size));
    Unit {
        q: px(4),
        text: text_scale::scale(),
        grow: Grow { time: grow(TIME_PX), date: grow(TITLE_PX), ui: grow(UI_PX) },
    }
}

/// The lines `text` wraps to in `max_w`, a word at a time.
fn wrapped(text: &str, max_w: u32) -> u32 {
    let (mut lines, mut line) = (1, String::new());
    for word in text.split(' ') {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if measure_aa(&next, UI_PX) <= max_w || line.is_empty() {
            line = next;
        } else {
            (lines, line) = (lines + 1, word.to_string());
        }
    }
    lines
}

/// What the prompt's empty field says Enter and Esc do (render/lock/prompt.rs).
fn keys(step: ChooseStep, purpose: Purpose) -> String {
    let primary = match step {
        ChooseStep::Current | ChooseStep::New => words::NEXT,
        _ => words::SAVE,
    };
    let secondary = if purpose == Purpose::First { words::NOT_NOW } else { words::CANCEL };
    format!("{} {primary}, {} {secondary}", words::ENTER_FOR, words::ESC_FOR)
}

#[test]
fn every_word_of_the_lock_and_its_prompt_reads_whole_at_every_size() {
    for (q, out) in SCREENS {
        set_scale(q);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let at = |what: &str| format!("{}x{} size {steps}: {what}", out.2, out.3);
            // The lock screen: its hint in the field, or on the line under it.
            let l = places(out, unit());
            let hint = measure_aa(words::FIELD_HINT, UI_PX);
            assert!(hint <= l.field.2 - 2 * px(FIELD_PAD) || hint <= out.2, "{}", at("hint"));
            let wait =
                format!("99 {}. {} 300 {}", words::WRONG_MANY, words::WAIT_BEFORE, words::SECONDS);
            for note in [words::NO_ANSWER, words::CHECKING, words::WRONG_ONE, wait.as_str()] {
                assert!(measure_aa(note, UI_PX) <= out.2, "{}", at(note));
            }
            // Over the wallpaper all of it is on the card, with room each side.
            // The battery's line is the last (render/lock/battery.rs), and the
            // card ends inside the band a tick shows, so it can come and go.
            let c = card(out, unit(), line_h(UI_PX) * 3 / 2 + line_h(UI_PX));
            let band = tick_band(out, unit(), 4 * line_h(UI_PX) + unit().px(CARD_ABOVE));
            assert!(c.1 + c.3 <= band.1 + band.3, "{}", at("the foot of the card"));
            let on = |text: &str, size: f32| measure_aa(text, size) + 2 * px(MARGIN) <= c.2;
            let battery = "Battery 100%, plugged in, not charging";
            for note in [words::FIELD_HINT, words::NO_ANSWER, wait.as_str(), battery] {
                assert!(on(note, UI_PX), "{}", at(note));
            }
            assert!(on("10:48 PM", TIME_PX) && on("Wed 28 Nov", TITLE_PX), "{}", at("clock"));
            assert!(c.2 < out.2 && c.3 < out.3, "{}", at("the picture shows round the card"));
            // The prompt.
            let p = prompt(out, unit());
            let max_w = p.panel.2 - 2 * px(MARGIN);
            for t in [words::CHOOSE_FIRST, words::CHOOSE_CHANGE] {
                assert!(measure_aa(t, TITLE_PX) <= max_w, "{}", at(t));
            }
            for t in [
                words::ASK_CURRENT,
                words::ASK_NEW,
                words::ASK_AGAIN,
                words::TOO_SHORT,
                words::TOO_LONG,
                words::NOT_TEXT,
                words::MISMATCH,
                words::NOT_CURRENT,
                words::WAIT_THEN,
                words::NOT_SAVED,
            ] {
                assert!(measure_aa(t, UI_PX) <= max_w, "{}", at(t));
            }
            for t in [words::SAVE, words::NEXT, words::NOT_NOW, words::CANCEL, words::SAVING] {
                assert!(measure_aa(t, UI_PX) <= p.primary.2 - 2 * px(LABEL_PAD), "{}", at(t));
            }
            for purpose in [Purpose::First, Purpose::Change] {
                for step in [ChooseStep::Current, ChooseStep::New, ChooseStep::Again] {
                    let k = keys(step, purpose);
                    assert!(measure_aa(&k, UI_PX) <= p.field.2 - 2 * px(FIELD_PAD), "{}", at(&k));
                }
            }
            // The warning, wrapped, between the title and the field's label.
            let top = p.panel.1 + px(MARGIN) + line_h(TITLE_PX) + line_h(UI_PX) / 3;
            let label = p.field.1.saturating_sub(line_h(UI_PX) + px(6));
            let need = wrapped(words::CANNOT_RECOVER, max_w) * line_h(UI_PX);
            assert!(top + need <= label, "{}", at("the warning"));
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}

/// Enter does what the step's button does and Esc what the other does, at
/// every step of both prompts, as the field says.
#[test]
fn enter_and_esc_do_what_the_prompt_says_at_every_step() {
    for purpose in [Purpose::First, Purpose::Change] {
        let mut c = Choose::new(purpose);
        let mut seen = Vec::new();
        while c.step() != ChooseStep::Saving {
            let step = c.step();
            seen.push(step);
            let mut other = Choose::new(purpose);
            while other.step() != step {
                "a good passphrase".chars().for_each(|ch| _ = other.key(ch as u32));
                other.key(KEY_ENTER);
            }
            assert_eq!(other.key(KEY_ESC), Chosen::Cancel, "Esc at {step:?}");
            "a good passphrase".chars().for_each(|ch| _ = c.key(ch as u32));
            let went = c.key(KEY_ENTER);
            assert!(went == Chosen::Redraw || went == Chosen::Save, "Enter at {step:?}: {went:?}");
        }
        let want: &[ChooseStep] = match purpose {
            Purpose::First => &[ChooseStep::New, ChooseStep::Again],
            Purpose::Change => &[ChooseStep::Current, ChooseStep::New, ChooseStep::Again],
        };
        assert_eq!(seen, want, "{purpose:?}");
    }
}
