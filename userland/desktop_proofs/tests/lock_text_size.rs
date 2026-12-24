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

//! The lock screen and its passphrase prompt at every text size up to 200%,
//! on every display scale, each line grown as the shell grows it
//! (render/lock/unit.rs): the clock ends above the date, the date above the
//! field, and the field holds its hint; the field is as wide at every size,
//! so it shows the same dots for what is typed and never cuts or reflows the
//! input differently; the prompt holds its title, three body lines and its
//! label above the field, and the buttons under it, inside its panel. Its
//! own binary, so setting the scale and the text size races no other test.

use desktop_proofs::shell_lock::geometry::{places, prompt, Grow, Unit, TEXT_ONE};
use desktop_proofs::ui_font::{line_h, px, scaled, set_scale, TITLE_PX, UI_PX};
use nonos_toolkit::font::ttf::{line_extra, text_scale};

const TIME_PX: f32 = 64.0;

fn unit() -> Unit {
    let grow = |size: f32| line_extra(scaled(size));
    Unit {
        q: px(4),
        text: text_scale::scale(),
        grow: Grow { time: grow(TIME_PX), date: grow(TITLE_PX), ui: grow(UI_PX) },
    }
}

/// The display scale at the usual text size, with nothing grown.
fn usual() -> Unit {
    Unit { q: px(4), text: TEXT_ONE, grow: Grow::default() }
}

#[test]
fn the_lock_screen_and_prompt_hold_their_lines_at_every_text_size() {
    for (q, out) in [(4, (0, 0, 1920, 1080)), (8, (0, 0, 3840, 2160)), (5, (0, 0, 2560, 1440))] {
        set_scale(q);
        text_scale::set_steps(1);
        assert_eq!(
            places(out, unit()),
            places(out, usual()),
            "q={q}: the usual size moved the lock screen"
        );
        assert_eq!(
            prompt(out, unit()),
            prompt(out, usual()),
            "q={q}: the usual size moved the prompt"
        );
        let width = places(out, unit()).field.2;
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (p, ui) = (places(out, unit()), line_h(UI_PX));
            assert!(
                p.time_y + line_h(TIME_PX) <= p.date_y,
                "q={q} size {steps}: the clock meets the date"
            );
            assert!(
                p.date_y + line_h(TITLE_PX) <= p.field.1,
                "q={q} size {steps}: the date meets the field"
            );
            assert!(ui < p.field.3, "q={q} size {steps}: the field's hint");
            assert!(p.note_y + ui <= out.3, "q={q} size {steps}: the note is off the screen");
            assert_eq!(
                p.field.2, width,
                "q={q} size {steps}: the field's width, which sets its dots"
            );
            let r = prompt(out, unit());
            let text = line_h(TITLE_PX) + ui / 3 + 4 * ui + px(6);
            assert!(
                r.panel.1 + px(22) + text <= r.field.1,
                "q={q} size {steps}: the prompt's text"
            );
            assert!(
                r.field.1 + r.field.3 <= r.primary.1,
                "q={q} size {steps}: the field meets the buttons"
            );
            assert!(
                ui < r.primary.3 && ui < r.field.3,
                "q={q} size {steps}: a button's or the field's line"
            );
            assert!(
                r.primary.1 + r.primary.3 <= r.panel.1 + r.panel.3,
                "q={q} size {steps}: off the panel"
            );
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
