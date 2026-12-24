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

//! The Files window at every Text size on a 1080p, 1440p and 2160p canvas:
//! Home's bands stack without one running into the next, and the sidebar's
//! rows stand clear of each other, each group label above the row it heads.
//! At the largest size, Home and a list are drawn and checked against their
//! goldens. Its own binary, so the text size and the scale race no other
//! test. SETUP_GOLDEN=update refreshes the frames.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
#[path = "screens/states.rs"]
mod states;

use files_screen_proofs::fm::event_side::shown_rows;
use files_screen_proofs::fm::home_geom::{cat_h, cat_row_y, cats_label_y, date_px, date_y};
use files_screen_proofs::fm::home_geom::{greets, home_lines, journal_bottom, stor_h};
use files_screen_proofs::fm::home_geom::{stor_label_y, stor_row_y};
use files_screen_proofs::fm::layout::metrics;
use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::manifest::manifest;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::sidebar_metrics::line_box;
use files_screen_proofs::fm::sidebar_model::SideKind;
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};
use nonos_toolkit::widgets::SectionHeader;

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 3] = [(1920, 1080), (2560, 1440), (3840, 2160)];

/// Every screen the goldens draw: the sidebar is beside each of them.
const SCREENS: [fn() -> State; 6] = [
    states::home,
    states::documents_list,
    states::root_grid,
    states::store_silent,
    states::new_folder,
    states::help,
];

/// The content area the runner gives the window on a canvas, at the text
/// size in force: the title bar above it grows with the text.
fn window(dw: u32, dh: u32) -> (u32, u32) {
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters_for(dw, dh));
    (c.w, c.h)
}

fn sized(state: fn() -> State, (w, h): (u32, u32)) -> State {
    let mut s = state();
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    s
}

/// Home, band by band: the greeting and the date over the category label,
/// the category row over the journal, the journal over the storage label,
/// the storage row over the footer. At the usual size the greeting shows
/// on every canvas, as it always did.
fn home_stacks(s: &State, at: &str, steps: u8) {
    let h = s.win_h;
    if greets(h) {
        assert!(
            date_y() + line_box(date_px()) <= cats_label_y(h),
            "{at}: the date runs into CATEGORIES"
        );
    } else {
        assert!(steps > 1, "{at}: the greeting gave way at the usual text size");
    }
    let cats_end = cat_row_y(h) + cat_h();
    assert!(cats_end <= stor_label_y(h), "{at}: the category row reaches the storage label");
    for line in home_lines(s, 0) {
        assert!(line.y >= cats_end, "{at}: a journal row under the category row");
        assert!(line.y + line.h <= journal_bottom(h), "{at}: a journal row over the storage label");
    }
    assert!(
        stor_row_y(h) + stor_h() <= h.saturating_sub(metrics().footer_h),
        "{at}: the storage row under the footer"
    );
}

/// The sidebar's stacked rows, top to bottom, each clear of the one before
/// it, and each group label as tall as the header it draws.
fn side_stacks(s: &State, at: &str) {
    let rows = shown_rows(s);
    let stacked: Vec<_> = rows.iter().filter(|r| !matches!(r.kind, SideKind::Storage)).collect();
    for pair in stacked.windows(2) {
        assert!(
            pair[0].y + pair[0].h <= pair[1].y,
            "{at}: {:?} runs into {:?}",
            pair[0].label,
            pair[1].label
        );
    }
    for r in stacked.iter().filter(|r| matches!(r.kind, SideKind::Label)) {
        let drawn = SectionHeader::new(&r.label).size().1;
        assert!(drawn <= r.h, "{at}: {} drawn {drawn} tall in a band of {}", r.label, r.h);
    }
}

/* One test: the text size and the scale are one setting for the process. */
#[test]
fn files_at_every_text_size_stacks_clear_and_its_largest_matches_its_goldens() {
    for steps in 0..step_count() {
        set_steps(steps);
        for (dw, dh) in CANVASES {
            let size = window(dw, dh);
            let at = format!("{dw}x{dh} at text step {steps}");
            home_stacks(&sized(states::home, size), &at, steps);
            for state in SCREENS {
                side_stacks(&sized(state, size), &at);
            }
        }
    }
    set_steps(step_count() - 1);
    let size = window(1920, 1080);
    for (name, state) in [
        ("files_07_home_largest", states::home as fn() -> State),
        ("files_08_list_largest", states::documents_list),
    ] {
        let s = sized(state, size);
        let (w, h) = size;
        let mut px = vec![0u32; (w * h) as usize];
        paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
        check(name, &Shot { w, h, px });
    }
    set_steps(1);
}
