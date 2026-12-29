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

//! The Files window at every Text size on a 1024x768, 1080p, 1440p and 2160p
//! canvas: the rail's wordmark is a whole word; Home's bands stack without
//! one running into the next; the sidebar's rows stand clear of each other,
//! each group label above the row it heads; a list row says its name whole
//! while a meta column can give way, and the info panel says it whole once
//! none can; the info panel's lines stack clear and each value is said whole;
//! a grid card holds at every size each name it holds at the usual size; and
//! the key help says every key whole, on as many pages as it needs, which
//! Space turns. At the largest size, Home, a list, the grid and each page of
//! the help are drawn on the 1080p and the 1024x768 canvas and checked
//! against their goldens. Its own binary, so the text size and the scale race
//! no other test. SETUP_GOLDEN=update refreshes the frames.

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

use files_screen_proofs::fm::event_dispatch::on_event;
use files_screen_proofs::fm::event_side::shown_rows;
use files_screen_proofs::fm::help_pages::{help_layout, KEYS};
use files_screen_proofs::fm::home_geom::{cat_h, cat_row_y, cats_label_y, date_px, date_y};
use files_screen_proofs::fm::home_geom::{greets, home_lines, journal_bottom, stor_h};
use files_screen_proofs::fm::home_geom::{stor_label_y, stor_row_y};
use files_screen_proofs::fm::info_file::file_rows;
use files_screen_proofs::fm::info_geom::info_geom;
use files_screen_proofs::fm::info_row::kv_under;
use files_screen_proofs::fm::info_sizes::{SEC_PX, SUB_PX, TITLE_PX};
use files_screen_proofs::fm::layout::{content_w, content_x, font, metrics, px};
use files_screen_proofs::fm::layout::{GRID_NAME_PX, KV_PX, ROW_NAME_PX};
use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::list_cols::cols;
use files_screen_proofs::fm::manifest::manifest;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::paint_row::TAG_GAP;
use files_screen_proofs::fm::paint_row_tile::row_tile;
use files_screen_proofs::fm::sidebar_brand::{brand_px, brand_room, brand_word};
use files_screen_proofs::fm::sidebar_metrics::line_box;
use files_screen_proofs::fm::sidebar_model::SideKind;
use files_screen_proofs::fm::state::{Mode, State};
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::{InputEvent, InputKind, PaintBuffer};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};
use nonos_toolkit::widgets::{text, SectionHeader};

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 4] = [(1024, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

/// Every screen the goldens draw: the sidebar is beside each of them.
const SCREENS: [fn() -> State; 8] = [
    states::home,
    states::documents_list,
    states::root_grid,
    states::store_silent,
    states::new_folder,
    states::help,
    states::kept_and_shut,
    states::keep_asked,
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

/// The rail's wordmark: the whole name where it fits and always at the usual
/// size, else the window's own word, whole beside the mark; never cut.
fn brand_whole(at: &str, steps: u8) {
    let word = brand_word(brand_room(), brand_px());
    assert!(
        word == "NØNOS Files" || (steps > 1 && word == "Files"),
        "{at}: the wordmark reads {word:?}"
    );
}

/// A list row says its name whole while a meta column is left to give way;
/// a name cut once every one has, the info panel beside the list says whole
/// when the cursor is on its row.
fn list_names_whole((w, h): (u32, u32), at: &str) {
    let s = sized(states::documents_list, (w, h));
    let c = cols(content_x(), content_w(w));
    let metas = c.cols[1..].iter().any(|col| col.shown());
    let mut px_buf = vec![0u32; (w * h) as usize];
    let fb = &mut PaintBuffer { pixels: &mut px_buf, stride_words: w, width: w, height: h };
    for (i, entry) in s.entries.iter().enumerate() {
        let name = entry.label.trim_end_matches('/');
        let room = c.tag_end.saturating_sub(row_tile(fb, entry, 0, c.tile_x) + px(TAG_GAP));
        if text::width(name, font(ROW_NAME_PX)) <= room {
            continue;
        }
        assert!(!metas, "{at}: the list cuts {name:?} beside a meta column");
        let mut s2 = sized(states::documents_list, (w, h));
        s2.cursor = i;
        let Some(g) = info_geom(&s2, w, h) else { panic!("{at}: no panel beside {name:?}") };
        assert!(
            text::width(name, font(TITLE_PX)) <= g.w,
            "{at}: neither the list nor the panel says {name:?} whole"
        );
    }
}

fn line(size: f32) -> u32 {
    line_height(font(size)).max(0) as u32
}

/// The info panel beside a list, on a file and on a folder: the title over
/// the location line, that over the rule, the Quick Actions heading over its
/// tiles and the Tags heading over its chips; and each of the file's values
/// beside its label, or under it and whole.
fn info_stacks(s: &State, at: &str) {
    for cursor in [1, 0] {
        let mut s2 = sized(states::documents_list, (s.win_w, s.win_h));
        s2.cursor = cursor;
        let Some(g) = info_geom(&s2, s2.win_w, s2.win_h) else { panic!("{at}: no panel") };
        assert!(g.title_y + line(TITLE_PX) <= g.loc_y, "{at}: the title runs into the location");
        assert!(g.loc_y + line(SUB_PX) <= g.rule_y, "{at}: the location runs into the rule");
        assert!(
            g.quick_head + line(SEC_PX) <= g.quick_y,
            "{at}: Quick Actions runs into its tiles"
        );
        assert!(g.tags_head + line(SEC_PX) <= g.chips_y, "{at}: Tags runs into its chips");
        let entry = &s2.entries[cursor];
        if entry.is_dir {
            continue;
        }
        for (label, value) in file_rows(entry) {
            let wide = text::width(&value, font(KV_PX));
            let room = match kv_under(g.w, label, &value) {
                true => g.w,
                false => g.w.saturating_sub(text::width(label, font(KV_PX)) + px(12)),
            };
            assert!(wide <= room, "{at}: {label} {value:?} {wide} wide in a room of {room}");
        }
    }
}

/// The names of the root grid that a card holds whole, in the room the card
/// leaves its name.
fn grid_holds(size: (u32, u32)) -> Vec<String> {
    let s = sized(states::root_grid, size);
    let room = metrics().grid_cell_w.saturating_sub(px(16));
    let names = s.entries.iter().map(|e| e.label.trim_end_matches('/').to_string());
    names.filter(|n| text::width(n, font(GRID_NAME_PX)) <= room).collect()
}

/// The key help: every key once, in order, over the pages; what it does
/// whole, each line inside its room; each key above the foot and below the
/// one before it in its column. At the usual size and below, one page.
fn help_says_every_key(w: u32, h: u32, at: &str, steps: u8) {
    let l = help_layout(w, h);
    let keys: Vec<usize> = l.pages.iter().flatten().map(|p| p.key).collect();
    assert_eq!(keys, (0..KEYS.len()).collect::<Vec<_>>(), "{at}: each key once, in order");
    assert!(steps > 1 || l.pages.len() == 1, "{at}: the help pages at the usual text size");
    for page in &l.pages {
        for (i, p) in page.iter().enumerate() {
            let does = KEYS[p.key].1;
            let said: Vec<&str> = p.lines.iter().map(|&(s, e)| &does[s..e]).collect();
            assert_eq!(said.join(" "), does, "{at}: {:?} said whole", KEYS[p.key].0);
            for line in &said {
                assert!(
                    text::width(line, l.body_px) <= l.room,
                    "{at}: {line:?} wider than its room"
                );
            }
            let end = p.y + p.lines.len() as u32 * l.line;
            assert!(end <= l.foot_y, "{at}: {:?} runs into the foot", KEYS[p.key].0);
            if let Some(next) = page.get(i + 1).filter(|n| n.x == p.x) {
                assert!(end <= next.y, "{at}: {:?} runs into the next key", KEYS[p.key].0);
            }
        }
    }
}

fn press(s: &mut State, ch: char) {
    let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
    let (kind, code) = (InputKind::KeyDown, ch as u32);
    on_event(s, InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns });
}

/// The help as a person reaches it at the largest text size: `?` opens it on
/// its first page, Space turns to each page and round to the first, and any
/// other key closes it.
fn space_turns_the_help(size: (u32, u32)) -> State {
    let mut s = sized(states::documents_list, size);
    let pages = help_layout(s.win_w, s.win_h).pages.len();
    assert!(pages > 1, "the help pages at the largest text size");
    press(&mut s, '?');
    assert!(matches!(s.mode, Mode::Help) && s.help_page == 0, "? opens the help on its first page");
    for turn in 1..=pages {
        press(&mut s, ' ');
        assert_eq!(s.help_page, turn % pages, "Space turns to the next page, then the first");
    }
    press(&mut s, 'q');
    assert!(matches!(s.mode, Mode::Browse), "any other key closes the help");
    press(&mut s, '?');
    assert_eq!(s.help_page, 0, "the help opens again on its first page");
    s
}

/// One frame of the window as `paint` draws it, against its golden.
fn draw(name: &str, s: &State) {
    let (w, h) = (s.win_w, s.win_h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    check(name, &Shot { w, h, px });
}

/* One test: the text size and the scale are one setting for the process. */
#[test]
fn files_at_every_text_size_stacks_clear_and_its_largest_matches_its_goldens() {
    set_steps(1);
    let usual: Vec<_> = CANVASES.iter().map(|&(dw, dh)| grid_holds(window(dw, dh))).collect();
    for steps in 0..step_count() {
        set_steps(steps);
        for (dw, dh) in CANVASES {
            let size = window(dw, dh);
            let at = format!("{dw}x{dh} at text step {steps}");
            home_stacks(&sized(states::home, size), &at, steps);
            help_says_every_key(size.0, size.1, &at, steps);
            info_stacks(&sized(states::documents_list, size), &at);
            brand_whole(&at, steps);
            list_names_whole(size, &at);
            let held = grid_holds(size);
            for name in &usual[CANVASES.iter().position(|c| *c == (dw, dh)).unwrap_or(0)] {
                assert!(
                    held.contains(name),
                    "{at}: a grid card cuts {name:?}, whole at the usual size"
                );
            }
            for state in SCREENS {
                side_stacks(&sized(state, size), &at);
            }
        }
    }
    set_steps(step_count() - 1);
    let size = window(1920, 1080);
    let mut help = space_turns_the_help(size);
    for (name, state) in [
        ("files_07_home_largest", states::home as fn() -> State),
        ("files_08_list_largest", states::documents_list),
        ("files_11_grid_largest", states::root_grid),
    ] {
        draw(name, &sized(state, size));
    }
    for (page, name) in
        ["files_09_help_largest_page_1", "files_10_help_largest_page_2"].iter().enumerate()
    {
        help.help_page = page;
        draw(name, &help);
    }
    let small = window(1024, 768);
    let mut help = space_turns_the_help(small);
    for (name, state) in [
        ("files_12_home_largest_1024x768", states::home as fn() -> State),
        ("files_13_list_largest_1024x768", states::documents_list),
        ("files_14_grid_largest_1024x768", states::root_grid),
    ] {
        draw(name, &sized(state, small));
    }
    let pages = help_layout(small.0, small.1).pages.len();
    for page in 0..pages {
        help.help_page = page;
        draw(&format!("files_15_help_largest_1024x768_page_{}", page + 1), &help);
    }
    set_steps(1);
}
