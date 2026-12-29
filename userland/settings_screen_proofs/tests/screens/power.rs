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
//! read-only, so the cursor never stops on them. End stops on the last field
//! and keeps it in view; Page Down from there brings the whole card. Its
//! goldens hold the page at the usual and the largest text with a battery at
//! 3%.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::{InputEvent, InputKind, PaintBuffer, KEY_END, KEY_PAGE_DOWN};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;
use settings_screen_proofs::settings::event::on_event;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::power::Battery;
use settings_screen_proofs::settings::state::{state_new, view_h, State};
use settings_screen_proofs::settings::ui::scroll::cursor_rect;
use settings_screen_proofs::settings::ui::walk::{walk, Item};

use crate::golden::check;
use crate::shot::Shot;

const CANVAS: (u32, u32) = (1920, 1080);

/// The General page in the window the runner opens on a 1080p canvas, at
/// text step `step`, with a battery at 3%.
pub fn general(step: u8) -> State {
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

pub fn key(s: &mut State, code: u32) {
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
        let mut s = general(step);
        key(&mut s, KEY_END);
        let (y, h) = cursor_rect(&s).unwrap();
        let top = s.scroll_px[Section::General.index()];
        assert!(
            y >= top && y + h <= top + view_h(&s),
            "text step {step}: End hides the last field"
        );
        for keys in [&[KEY_END, KEY_PAGE_DOWN][..], &[KEY_PAGE_DOWN; 4]] {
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

pub fn shot(s: &State) -> Shot {
    let (w, h) = (s.win_w, s.win_h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

/// Every value the card can show, at every text size, within the half of
/// the row the toolkit gives a value, so none is cut with an ellipsis.
fn values_fit_at_every_text_size() {
    use nonos_toolkit::design::text_role::TextRole;
    use nonos_toolkit::widgets::text;
    use settings_screen_proofs::settings::state::power::{
        battery_value, AIRPLANE_VALUE, LID, PROFILE, SLEEP,
    };
    use settings_screen_proofs::settings::ui::note_wrap::note_w;
    let mut values = vec![PROFILE.to_string(), SLEEP.into(), AIRPLANE_VALUE.into(), LID.into()];
    for b in [
        Battery::Percent(100),
        Battery::Percent(3),
        Battery::Charging(99),
        Battery::PluggedIn(99),
        Battery::None,
        Battery::Unreadable,
    ] {
        let (n, words, _) = battery_value(b);
        values.push(format!("{}{words}", n.map_or(String::new(), |p| p.to_string())));
    }
    for step in 0..text_scale::step_count() {
        let s = general(step);
        let half = note_w(s.win_w) / 2;
        let px = scale().font(TextRole::Body.px());
        for v in &values {
            let w = text::width(v, px);
            assert!(w <= half, "text step {step}: {v:?} is {w} px, the value has {half}");
        }
    }
}

/* One test: the text size is one setting for the process, so the keys of
 * every page are held here too. */
#[test]
fn the_power_card_is_reached_by_keyboard_and_matches_its_goldens() {
    reached_by_keyboard_at_every_text_size();
    crate::keys::every_page_is_read_to_its_end_by_keyboard();
    crate::keys::every_section_and_the_search_are_reached_by_keys_both_ways();
    crate::wifi_steps::a_join_says_each_step_and_matches_its_goldens();
    crate::wifi_join_plain::sign_in_matches_its_golden();
    crate::bt::pairing_by_keyboard_matches_its_goldens();
    crate::bt_outcome::a_pairing_says_how_it_came_out();
    crate::scan_words::the_networks_list_reads_in_plain_words();
    crate::no_radio::no_radio_hardware_reads_plainly_and_asks_nothing();
    crate::airplane::airplane_mode_turns_both_radios_off();
    crate::scan_list::the_scan_list_wraps_and_matches_its_goldens();
    values_fit_at_every_text_size();
    crate::whole::no_row_is_cut_at_the_usual_text_size();
    crate::whole::no_row_is_cut_at_any_text_size();
    crate::whole::the_graphics_row_is_whole_at_every_text_size();
    crate::titles::every_window_title_is_whole_at_every_text_size();
    crate::titles::the_settings_title_bar_at_the_largest_size_matches_its_goldens();
    crate::clock::values_fit_at_every_text_size();
    crate::no_internet::the_value_fits_at_every_text_size();
    crate::no_internet::the_sign_in_page_is_read_whole_at_every_text_size();
    crate::network_access::every_control_is_reached_in_view_at_every_text_size();
    for (name, step) in
        [("settings_power_usual", 1), ("settings_power_largest", text_scale::step_count() - 1)]
    {
        let mut s = general(step);
        key(&mut s, KEY_END);
        key(&mut s, KEY_PAGE_DOWN);
        check(name, &shot(&s));
    }
    crate::clock::matches_its_golden();
    crate::no_internet::matches_its_golden();
    crate::network_access::matches_its_goldens_at_the_largest_text();
    crate::security::matches_its_goldens();
    text_scale::set_steps(1);
}
