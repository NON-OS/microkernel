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

//! The sidebar, every page's head and every row of every page at every text
//! size: no entry's label, page title or subtitle, or row's label, note or
//! value is cut. Each is painted with the toolkit watching its text (toolkit
//! text/watch.rs), the sidebar on every page, on a 1080p canvas and on the
//! 1024x768 canvas of a screen with no GPU, and the test fails on any line
//! laid short with an ellipsis or drawn past its clip, naming it. Every entry
//! also lies inside the sidebar and the window, and every head and row inside
//! the band the walker gives it. The search's head, for a query that finds
//! settings, one that finds none and the longest the field holds, wraps
//! inside its band, and a pointer on each result row below it names that
//! row. Each entry stays whole when the display scale changes and the Text
//! size does not. Then the Accessibility
//! page, whose entry is the widest and whose subtitle wraps first, is held
//! to goldens at the usual and the largest text. Its own binary: the scale, the Text size and the watch are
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
use nonos_toolkit::font::ttf::{measure, text_scale};
use nonos_toolkit::text::watch;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::section::{Section, SECTIONS};
use settings_screen_proofs::settings::section_text::{nav, subtitle};
use settings_screen_proofs::settings::state::{state_new, view_h, State};
use settings_screen_proofs::settings::ui::hover::target_at;
use settings_screen_proofs::settings::ui::hover_look::found;
use settings_screen_proofs::settings::ui::metrics::metrics;
use settings_screen_proofs::settings::ui::nav_geom::{pitch, row_w, row_x, row_y};
use settings_screen_proofs::settings::ui::note_wrap::{lines_at, page_head_h};
use settings_screen_proofs::settings::ui::results_geom::row_y as result_y;
use settings_screen_proofs::settings::ui::target::Target;
use settings_screen_proofs::settings::ui::walk::{walk, Item};
use settings_screen_proofs::settings::ui::{page_head, results_head, row, sidebar};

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

/// The sidebar keeps the width of its widest entry for as long as the display
/// scale and the Text size stay as they are (ui/metrics.rs). Here each text
/// step is drawn on a 1x canvas and then on a 2x one, so a width kept past a
/// change of scale alone is drawn too, and cuts an entry or leaves it outside.
fn no_entry_is_cut_after_a_change_of_scale() {
    let mut lost = Vec::new();
    for step in 0..text_scale::step_count() {
        for (dw, dh) in [(1024, 768), (3840, 2160), (1024, 768)] {
            let s = window(dw, dh, step, Section::Accessibility);
            let at = format!("{dw}x{dh}, text step {step}");
            lost.extend(cuts(&s).into_iter().map(|c| format!("{at}: {c:?}")));
            lost.extend(outside(&s).into_iter().map(|n| format!("{at}: {n} is outside")));
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The lines a note breaks into as they were found before the halving
/// search (ui/note_wrap.rs): every space measured from the start of the line.
fn lines_word_by_word(note: &str, max_w: u32, px: f32) -> Vec<String> {
    let fits = |s: &str| measure(s, px, false).max(0) as u32 <= max_w;
    let (mut rest, mut out) = (note.trim(), Vec::new());
    while !rest.is_empty() {
        let mut end = rest.len();
        if !fits(rest) {
            let first = rest.find(' ').unwrap_or(rest.len());
            let spaces = rest.match_indices(' ').map(|(i, _)| i);
            end = spaces.take_while(|&i| fits(&rest[..i])).last().unwrap_or(first);
        }
        out.push(rest[..end].to_string());
        rest = rest[end..].trim_start();
    }
    out
}

/// Every card note and page subtitle breaks where it broke word by word, at
/// every text size, from a width that holds one word a line to one that
/// holds the whole note.
fn notes_break_where_they_did() {
    let mut texts: Vec<&str> = SECTIONS.iter().map(|&at| subtitle(at)).collect();
    for at in SECTIONS {
        texts.extend(blocks_for(at).iter().filter_map(|b| b.note));
    }
    let mut moved = Vec::new();
    for step in 0..text_scale::step_count() {
        text_scale::set_steps(step);
        let px = metrics().note_px;
        for text in &texts {
            for max_w in (40..1600).step_by(23) {
                let mut now = Vec::new();
                let n = lines_at(text, max_w, px, |l| now.push(l.to_string()));
                let then = lines_word_by_word(text, max_w, px);
                if now != then || n as usize != then.len() {
                    moved.push(format!("step {step}, {max_w} wide: {text:?}"));
                }
            }
        }
    }
    text_scale::set_steps(1);
    assert!(moved.is_empty(), "{moved:#?}");
}

/// What the head of the page on show cut, painted alone in the pane, in the
/// band the walker gives it, with the watch told that band is its panel.
fn head_cuts(s: &State) -> Vec<(watch::Kind, String)> {
    let mut band = None;
    walk(s, |y, h, item| {
        if let Item::Head = item {
            band = Some((y, h));
        }
    });
    let (y, h) = band.expect("every page has a head");
    assert_eq!(h, page_head_h(s.section, s.win_w), "the walker's head band");
    let w = s.win_w - metrics().sidebar_w;
    let mut px = vec![0u32; (w * (y + h)) as usize];
    let _ = watch::take();
    watch::panel(Some([0, i64::from(y), i64::from(w), i64::from(y + h)]));
    let fb = &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: y + h };
    page_head::paint(fb, s.section, y as i32);
    watch::panel(None);
    watch::take()
}

/// What the rows of the page on show cut, each painted alone at the top of
/// a buffer as tall as the band the walker gives it, that band named as its
/// panel, as wide as the pane draws a card, with nothing under the cursor or
/// the pointer.
fn row_cuts(s: &State) -> Vec<(watch::Kind, String)> {
    let (blocks, w, x) =
        (blocks_for(s.section), s.win_w - metrics().sidebar_w, metrics().pane_pad_x);
    let mut bands = Vec::new();
    walk(s, |_, h, item| {
        if let Item::Row(bi, ri) = item {
            bands.push((&blocks[bi].rows[ri], h));
        }
    });
    let mut cuts = Vec::new();
    for (r, h) in bands {
        let mut px = vec![0u32; (w * h) as usize];
        let _ = watch::take();
        watch::panel(Some([0, 0, i64::from(w), i64::from(h)]));
        let fb = &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        let at = nonos_toolkit::widgets::Rect { x, y: 0, w: w - 2 * x, h };
        row::paint(fb, s, r, 0, at, usize::MAX);
        watch::panel(None);
        cuts.extend(watch::take());
    }
    cuts
}

fn no_row_is_cut_at_any_text_size() {
    let mut lost = Vec::new();
    for (dw, dh) in CANVASES {
        for step in 0..text_scale::step_count() {
            for on in SECTIONS {
                let s = window(dw, dh, step, on);
                let at = format!("{dw}x{dh}, text step {step}, {}", nav(on));
                lost.extend(row_cuts(&s).into_iter().map(|c| format!("{at}: {c:?}")));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// Searches whose summary runs past one line at a large text size: two
/// that find settings, one of them a whole long label, one that finds none,
/// and the longest the field holds.
fn queries() -> Vec<String> {
    let longest = "wireless network passphrase ".repeat(16);
    let label = "Timezone (hours from UTC)".into();
    vec!["network".into(), label, "a setting nobody has".into(), longest]
}

/// The search head for `query` painted alone in the band its height gives
/// it, that band named as its panel; and every result row a pointer at its
/// top or its bottom names, which must be that row's.
fn search_cuts(s: &mut State, query: &str) -> Vec<String> {
    while s.search.text.pop() {}
    for b in query.bytes() {
        if !s.search.text.push(b) {
            break;
        }
    }
    let f = found(s).expect("a query on show");
    let (w, top) = (s.win_w - metrics().sidebar_w, metrics().pane_pad_top);
    let mut px = vec![0u32; (w * (top + f.head)) as usize];
    let _ = watch::take();
    watch::panel(Some([0, i64::from(top), i64::from(w), i64::from(top + f.head)]));
    let fb = &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: top + f.head };
    let q = String::from_utf8_lossy(&s.search.text.bytes[..s.search.text.len]).into_owned();
    results_head::paint(fb, &q, f.count, top as i32);
    watch::panel(None);
    let mut lost: Vec<String> = watch::take().into_iter().map(|c| format!("{c:?}")).collect();
    let x = (metrics().sidebar_w + metrics().pane_pad_x * 2) as i32;
    for i in 0..f.count {
        let top = result_y(i, f.head) as i32;
        for y in [top + 1, top + metrics().row_h as i32 - 1] {
            if y >= view_h(s) as i32 {
                continue;
            }
            if target_at(s, x, y, view_h(s), Some(f)) != Target::Result(i) {
                lost.push(format!("result {i} at y {y} is not under the pointer"));
            }
        }
    }
    lost
}

fn no_search_head_is_cut_at_any_text_size() {
    let (mut lost, mut wrapped_over_results) = (Vec::new(), false);
    for (dw, dh) in CANVASES {
        for step in 0..text_scale::step_count() {
            for q in queries() {
                let mut s = window(dw, dh, step, Section::General);
                let at = format!("{dw}x{dh}, text step {step}, {q:?}");
                lost.extend(search_cuts(&mut s, &q).into_iter().map(|c| format!("{at}: {c}")));
                let f = found(&s).expect("a query on show");
                wrapped_over_results |= f.count > 0 && f.head > metrics().head_h;
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
    assert!(wrapped_over_results, "no head above results wrapped, so no click was held to it");
}

fn no_head_is_cut_at_any_text_size() {
    let mut lost = Vec::new();
    for (dw, dh) in CANVASES {
        for step in 0..text_scale::step_count() {
            for on in SECTIONS {
                let s = window(dw, dh, step, on);
                let at = format!("{dw}x{dh}, text step {step}, {}", nav(on));
                lost.extend(head_cuts(&s).into_iter().map(|c| format!("{at}: {c:?}")));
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
fn every_entry_and_page_head_is_whole_and_matches_its_goldens() {
    no_entry_is_cut_at_any_text_size();
    no_entry_is_cut_after_a_change_of_scale();
    notes_break_where_they_did();
    no_head_is_cut_at_any_text_size();
    no_row_is_cut_at_any_text_size();
    no_search_head_is_cut_at_any_text_size();
    the_watch_sees_a_cut_label();
    let largest = text_scale::step_count() - 1;
    for (name, step) in [("settings_sidebar_usual", 1), ("settings_sidebar_largest", largest)] {
        check(name, &shot(&window(1920, 1080, step, Section::Accessibility)));
    }
    text_scale::set_steps(1);
}
