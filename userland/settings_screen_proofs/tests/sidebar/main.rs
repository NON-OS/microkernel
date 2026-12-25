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

//! The sidebar at every text size: no entry's label is cut. Each entry is
//! painted with the toolkit watching its text (toolkit text/watch.rs), on the
//! page it names and with every other page on show, on a 1080p canvas and
//! on the 1024x768 canvas of a screen with no GPU, and the test fails on any
//! line laid short with an ellipsis or drawn past its clip, naming it. Every
//! entry also lies inside the sidebar and the window. Then the Accessibility
//! page, whose entry is the widest, is held to goldens at the usual and the
//! largest text. Its own binary: the scale, the Text size and the watch are
//! the process's. SETUP_GOLDEN=update refreshes the frames.

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::text::watch;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::section::{Section, SECTIONS};
use settings_screen_proofs::settings::section_text::nav;
use settings_screen_proofs::settings::state::{state_new, State};
use settings_screen_proofs::settings::ui::metrics::metrics;
use settings_screen_proofs::settings::ui::nav_geom::{pitch, row_w, row_x, row_y};
use settings_screen_proofs::settings::ui::sidebar;

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 2] = [(1920, 1080), (1024, 768)];

/// The window the runner opens on a `dw`x`dh` canvas at text step `step`,
/// on `section`.
fn window(dw: u32, dh: u32, step: u8, section: Section) -> State {
    text_scale::set_steps(step);
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters_for(dw, dh));
    let mut s = state_new();
    (s.win_w, s.win_h) = (c.w, c.h);
    s.section = section;
    s
}

fn buffer(s: &State) -> Vec<u32> {
    vec![0u32; (s.win_w * s.win_h) as usize]
}

/// What the sidebar cut, painted alone, so nothing the pane draws is in it.
fn cuts(s: &State) -> Vec<(watch::Kind, String)> {
    let mut px = buffer(s);
    let (w, h) = (s.win_w, s.win_h);
    let _ = watch::take();
    sidebar::paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h }, s);
    watch::take()
}

/// Where an entry falls outside the sidebar or the window.
fn outside(s: &State) -> Vec<&'static str> {
    let (side, h) = (metrics().sidebar_w, s.win_h);
    let ends = |i: usize| (row_x() + row_w(), row_y(i, h) + pitch(h).0);
    let off = |i: usize| ends(i).0 > side || ends(i).1 > h;
    SECTIONS.iter().enumerate().filter(|&(i, _)| off(i)).map(|(_, at)| nav(*at)).collect()
}

fn no_entry_is_cut_at_any_text_size() {
    let mut lost = Vec::new();
    for (dw, dh) in CANVASES {
        for step in 0..text_scale::step_count() {
            for on in SECTIONS {
                let s = window(dw, dh, step, on);
                let at = format!("{dw}x{dh}, text step {step}, on {}", nav(on));
                lost.extend(cuts(&s).into_iter().map(|c| format!("{at}: {c:?}")));
                lost.extend(outside(&s).into_iter().map(|n| format!("{at}: {n} is outside")));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The watch sees a cut label: a sidebar narrower than its widest entry is
/// caught, so the test above cannot pass by watching nothing.
fn the_watch_sees_a_cut_label() {
    let s = window(1920, 1080, text_scale::step_count() - 1, Section::Accessibility);
    let (w, h) = (metrics().sidebar_w / 2, s.win_h);
    let mut px = vec![0u32; (w * h) as usize];
    let _ = watch::take();
    let narrow = nonos_toolkit::widgets::Rect { x: 0, y: 0, w, h: metrics().nav_h };
    let fb = &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    nonos_toolkit::widgets::NavItem::new(nav(Section::Accessibility)).draw(fb, narrow);
    let seen = watch::take();
    assert!(seen.iter().any(|(k, _)| *k == watch::Kind::Ellipsis), "{seen:?}");
}

fn shot(s: &State) -> Shot {
    let (w, h) = (s.win_w, s.win_h);
    let mut px = buffer(s);
    paint(s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

#[test]
fn every_sidebar_entry_is_whole_and_matches_its_goldens() {
    no_entry_is_cut_at_any_text_size();
    the_watch_sees_a_cut_label();
    let largest = text_scale::step_count() - 1;
    for (name, step) in [("settings_sidebar_usual", 1), ("settings_sidebar_largest", largest)] {
        check(name, &shot(&window(1920, 1080, step, Section::Accessibility)));
    }
    text_scale::set_steps(1);
}
