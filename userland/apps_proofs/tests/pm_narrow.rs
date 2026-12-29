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

//! Processes in every window from the narrowest it is laid out for, at every
//! display scale and text size: the name, the chips and the field of the head
//! never meet, no title, figure or name of the table is cut, and the cards
//! hold their longest lines. Its own binary, so setting the scale and the text
//! size races no other test.

use apps_proofs::metrics::{card_metrics, metrics, WIN_W};
use apps_proofs::pm::state::{Filter, Screen, Sort, FILTERS, SCREENS};
use apps_proofs::pm::ui::fit::{inspector, sidebar_w, MAIN_MIN, RAIL_W};
use apps_proofs::pm::ui::table_cols::title;
use apps_proofs::pm::ui::table_geom::table_fit::{fitting, name_min, LONGEST_NAME};
use apps_proofs::pm::ui::table_geom::{specs, Col, COLS_FULL, COLS_OVERVIEW};
use apps_proofs::pm::ui::{badge, card, chips, head_fit, pane_geom::pane_rect, screens::ovw_fit};
use apps_proofs::pm_window::laid;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::size::{SORT_MARK, SPACE};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::text::{mono_width, width};
use nonos_toolkit::widgets::{Rect, Table};

/// The window of a 1920x1080 desktop with three programs open, in pixels.
const THREE_OPEN: u32 = 1138;

fn head_shares_its_band(w: u32, screen: Screen, what: &str) {
    let (h, m) = (head_fit::head(w, screen), metrics());
    let left = sidebar_w(w) + m.pane_pad_x;
    let right = if inspector(screen, w) { w - m.inspector_w } else { w } - m.pane_pad_x;
    let (sx, sw) = h.search;
    assert!(sx >= left && sx + sw <= right, "{what}: the field leaves the pane");
    assert!(sw >= head_fit::search_min(), "{what}: the hint of the field is cut");
    let name = width(std::str::from_utf8(screen.nav_label()).unwrap(), m.title_px);
    let end = if h.title { left + name + m.search_meta_gap } else { left };
    for now in FILTERS {
        let row = chips::row(w, screen, now);
        assert_eq!(row.is_empty(), h.chips.is_none(), "{what}");
        let mut x = end;
        for c in &row {
            let label = width(std::str::from_utf8(c.names.label()).unwrap(), m.body_px);
            assert!(c.x >= x && label + m.chip_pad_x * 2 <= c.w, "{what}: a chip is cut");
            x = c.x + c.w;
        }
        assert!(row.is_empty() || x + m.search_meta_gap <= sx, "{what}: chips meet the field");
        assert!(row.is_empty() || row.iter().any(|c| c.names == now), "{what}: which one is on");
    }
    assert!(end <= sx, "{what}: the name meets the field");
}

/// The widest cell under each title, at the size the table draws it.
fn sample(col: Col) -> &'static str {
    match col {
        Col::Name | Col::Auth => "",
        Col::Pid => "99999",
        Col::State => "stopped",
        Col::Cpu => "100%",
        Col::Mem => "9999.9 MB",
        Col::Ipc | Col::Sysc => "999k",
    }
}

fn table_cuts_nothing(cols: &[Col], w: u32, sort: Sort, what: &str) {
    let (s, px) = (scale(), scale().font(TextRole::Body.px()));
    let shown = fitting(cols, w, sort);
    assert!(shown[0] == Col::Name, "{what}: every row keeps its name");
    let mark = s.px(SORT_MARK) + s.px(u32::from(SPACE.xs));
    for (col, (x, cw)) in shown.iter().zip(laid(&specs(&shown), w)) {
        let room = Table::text_rect(Rect { x, y: 0, w: cw, h: 1 }).w;
        let head = width(title(*col), px) + if *col == Col::Auth { 0 } else { mark };
        assert!(head <= room || *col == Col::State, "{what}: {} is cut", title(*col));
        assert!(width(title(*col), px) <= room, "{what}: {} is cut", title(*col));
        assert!(width(sample(*col), px) <= room, "{what}: a cell of {} is cut", title(*col));
        if *col == Col::Name {
            assert!(cw >= name_min(), "{what}: the name column");
            assert_eq!(badge::name(LONGEST_NAME.as_bytes(), room, true), LONGEST_NAME, "{what}");
        }
        if *col == Col::Auth {
            let c = card_metrics();
            let letters = (c.risk_slot_w + c.risk_slot_gap) * 4 + c.risk_slot_gap;
            let count = mono_width("99", metrics().num_px);
            assert!(letters + count <= room, "{what}: the letters of the authority");
            assert!(mono_width("H", metrics().num_px) <= c.risk_slot_w, "{what}: a letter");
        }
    }
}

fn cards_hold_their_lines(w: u32, what: &str) {
    let ((n, each), m, c) = (ovw_fit::cards(w), metrics(), card_metrics());
    assert!(n >= 1 && n * each + (n - 1) * c.card_gap <= w, "{what}: the cards leave the pane");
    let inner = each - c.card_pad * 2;
    for (figure, line) in [("9999.9 MB", "of 9999.9 MB"), ("100%", "user 100%  sys 100%  idle 0%")]
    {
        let px = card::figure_px(figure.as_bytes(), inner);
        assert!(mono_width(figure, px) <= inner, "{what}: {figure} leaves its card");
        let said = card::parts(line, inner, m.body_px);
        let whole = line == said || line[said.len()..].starts_with("  ");
        assert!(whole && !said.is_empty(), "{what}: {line:?} is cut to {said:?}");
    }
}

fn one_window(w: u32, what: &str) {
    for screen in SCREENS {
        head_shares_its_band(w, screen, what);
    }
    let pane = |screen| pane_rect(w, scale().px(780), inspector(screen, w)).w;
    for sort in [Sort::Cpu, Sort::Mem, Sort::Ipc, Sort::Sysc, Sort::Name, Sort::Pid] {
        table_cuts_nothing(&COLS_OVERVIEW, pane(Screen::Overview), sort, what);
        table_cuts_nothing(&COLS_FULL, pane(Screen::Processes), sort, what);
    }
    cards_hold_their_lines(pane(Screen::Overview), what);
}

/// Every proof that sets the scale or the text size, in one test so no two race.
#[test]
fn nothing_is_cut_and_nothing_overlaps_from_the_narrowest_window_up() {
    no_program_has_a_longer_name();
    the_folded_chip_reaches_every_filter();
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let (least, most) = (scale().px(RAIL_W + MAIN_MIN), scale().px(WIN_W));
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            for w in (least..=most).step_by(23).chain([least, most]) {
                one_window(w, &format!("q={q} text size {steps} window {w}"));
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(5);
    one_window(THREE_OPEN, "three programs open at 1080p");
    let head = head_fit::head(THREE_OPEN, Screen::Overview);
    assert!(!head.title && !head.folded, "there all four chips stay");
    let pane = pane_rect(THREE_OPEN, scale().px(612), inspector(Screen::Overview, THREE_OPEN));
    assert_eq!(ovw_fit::cards(pane.w).0, ovw_fit::CARDS, "and all four cards");
    set_scale(4);
}

/// Folded, one chip steps through every filter and back.
fn the_folded_chip_reaches_every_filter() {
    text_scale::set_steps(text_scale::step_count() - 1);
    let (w, mut now, mut seen) = (scale().px(RAIL_W + MAIN_MIN), Filter::All, Vec::new());
    for _ in FILTERS {
        let row = chips::row(w, Screen::Processes, now);
        assert!(row.len() == 1 && row[0].names == now);
        now = row[0].sets;
        seen.push(now);
    }
    text_scale::set_steps(1);
    assert!(FILTERS.iter().all(|f| seen.contains(f)) && now == Filter::All);
}

/// The name column is measured by the longest name a program runs under.
fn no_program_has_a_longer_name() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/userspace");
    let (mut dirs, mut names) = (vec![std::path::PathBuf::from(root)], 0);
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            for line in text.lines().filter(|l| l.contains("NAME: &str = \"")) {
                let name = line.split('"').nth(1).unwrap_or("");
                names += 1;
                let (w, most) = (width(name, 17.0), width(LONGEST_NAME, 17.0));
                assert!(w <= most, "{}: {name}", path.display());
            }
        }
    }
    assert!(names > 20, "{names} names read");
}
