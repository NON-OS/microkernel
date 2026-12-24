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

//! The Power card read by keyboard alone, at every text size: its rows are
//! read-only, so the cursor never stops on them, and the last stop above
//! them must still bring the whole card into view.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::{InputEvent, InputKind, KEY_END, KEY_PAGE_DOWN};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;
use settings_screen_proofs::settings::event::on_event;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::power::Battery;
use settings_screen_proofs::settings::state::{state_new, view_h, State};
use settings_screen_proofs::settings::ui::walk::{walk, Item};

const CANVAS: (u32, u32) = (1920, 1080);

/// The General page in the window the runner opens on a 1080p canvas, at
/// text step `step`, with a battery at 3%.
fn general(step: u8) -> State {
    let (dw, dh) = CANVAS;
    text_scale::set_steps(step);
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters_for(dw, dh));
    let mut s = state_new();
    (s.win_w, s.win_h) = (c.w, c.h);
    s.section = Section::General;
    s.battery = Battery::Percent(3);
    s
}

fn key(s: &mut State, code: u32) {
    let e = InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    on_event(s, e);
}

/// Where the Power card's last row ends, against what the pane shows.
fn power_bottom_shown(s: &State) -> (u32, u32) {
    let power = blocks_for(Section::General).iter().position(|b| b.title == "Power").unwrap();
    let mut bottom = 0;
    walk(s, |y, h, item| {
        if let Item::Card(bi) = item {
            if bi == power {
                bottom = y + h;
            }
        }
    });
    (bottom, s.scroll_px[Section::General.index()] + view_h(s))
}

fn reached_by_keyboard_at_every_text_size() {
    for step in 0..text_scale::step_count() {
        for keys in [&[KEY_END][..], &[KEY_PAGE_DOWN; 4]] {
            let mut s = general(step);
            for &k in keys {
                key(&mut s, k);
            }
            let (bottom, shown) = power_bottom_shown(&s);
            assert!(
                bottom <= shown,
                "text step {step}, {keys:?}: card ends at {bottom}, pane shows to {shown}"
            );
        }
    }
}

#[test]
fn the_power_card_is_reached_by_keyboard() {
    reached_by_keyboard_at_every_text_size();
    text_scale::set_steps(1);
}
