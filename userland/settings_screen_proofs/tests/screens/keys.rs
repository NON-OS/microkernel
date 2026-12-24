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

//! Every page of Settings read to its end by keyboard alone, at every text
//! size: on a page that walks its fields, End stops on the last and keeps it
//! in view, and Page Down then shows what is under it; on Wi-Fi and
//! Bluetooth, which keep their own keys, and on a page with at most one
//! field, Page Down, End and Home scroll the page itself.

use nonos_app_skeleton::{KEY_END, KEY_HOME, KEY_PAGE_DOWN};
use nonos_toolkit::font::ttf::text_scale;
use settings_screen_proofs::settings::section::SECTIONS;
use settings_screen_proofs::settings::state::view_h;
use settings_screen_proofs::settings::ui::scroll::{cursor_rect, max_scroll};

use crate::power::{general, key};

pub fn every_page_is_read_to_its_end_by_keyboard() {
    for step in 0..text_scale::step_count() {
        for sec in SECTIONS {
            let i = sec.index();
            let mut s = general(step);
            s.section = sec;
            let end = max_scroll(&s, view_h(&s));
            key(&mut s, KEY_END);
            // End shows the end of the page, or, where that would hide the
            // last field, stops with the field in view and Page Down brings
            // the rest.
            if s.scroll_px[i] != end {
                let (y, h) = cursor_rect(&s).expect("a field");
                let top = s.scroll_px[i];
                assert!(y >= top && y + h <= top + view_h(&s), "text step {step}, page {i}: End");
                key(&mut s, KEY_PAGE_DOWN);
                assert_eq!(s.scroll_px[i], end, "text step {step}, page {i}: End, Page Down");
            }
            key(&mut s, KEY_HOME);
            assert_eq!(s.scroll_px[i], 0, "text step {step}, page {i}: Home");
            for _ in 0..40 {
                key(&mut s, KEY_PAGE_DOWN);
            }
            assert_eq!(s.scroll_px[i], end, "text step {step}, page {i}: Page Down");
        }
    }
}
