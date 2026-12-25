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

//! Row::wrap: a row that grows with its text. Its every line fitting as one,
//! it is the row unwrapped, the same height and the same pixels, at every
//! text size and scale; given less than its height, it is drawn unwrapped.
//! At the largest text size in a column as narrow as Settings', it grows to
//! hold its lines, draws inside its box, and cuts no word; narrower, it is
//! never shorter.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::{LINE_GAP, SPACE};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, text_scale};
use nonos_toolkit::widgets::text::wrap_hard;
use nonos_toolkit::widgets::{Rect, Row};

use super::super::canvas::{Canvas, MARGIN};
use super::super::row::variants;
use super::super::serial::{serial, SCALES};

const FILL: u32 = 0xFF10_2030;

/// Every text size, the usual one (1) among them.
fn steps() -> std::ops::Range<u8> {
    0..text_scale::step_count()
}

fn drawn(row: &Row<'_>, at: Rect) -> Canvas {
    Canvas::new(at, FILL).painted(|fb| row.draw(fb, at))
}

/// Rows of Settings at the largest size: a name, a note under it, a value.
fn settings_rows() -> Vec<Row<'static>> {
    vec![
        Row::new("Show the battery's percentage in the menu bar"),
        Row::new("Automatically lock the screen")
            .note("After five minutes with no one at the keyboard"),
        Row::new("Bluetooth").value("Connected to the living room speaker"),
        Row::new("Wi-Fi network").value("Home").note("Joined with WPA3, signal strong").chevron(),
        Row::new("Text size").trailing(120).note("Every window draws its words this large"),
    ]
}

#[test]
fn a_wrapped_row_on_one_line_is_the_row_unwrapped() {
    let _g = serial();
    for step in steps() {
        text_scale::set_steps(step);
        for q in SCALES {
            nonos_toolkit::design::scale::set_scale(q);
            for w in [320u32, 640, 1200] {
                for (name, row) in variants() {
                    let h = row.size().1;
                    let at = Rect { x: MARGIN, y: MARGIN, w, h };
                    // In its unwrapped box: a row whose every line fits is the
                    // same row wrapped; one that is cut is cut the same way
                    // wrapped, unless its lines fit the room it has.
                    let (plain, wrapped) = (drawn(&row, at), drawn(&row.wrap(), at));
                    let same = plain.diff(&wrapped).is_empty();
                    let said = format!("{name} step {step} {q}q {w}");
                    if row.whole(at) {
                        assert!(same, "{said}: whole, and drawn otherwise wrapped");
                        assert_eq!(row.wrap().height(w), h, "{said}");
                    } else {
                        let fits = row.wrap().height(w) <= h;
                        assert!(same || fits, "{said}: drawn otherwise in less than its height");
                    }
                }
            }
        }
    }
    text_scale::set_steps(1);
}

#[test]
fn at_the_usual_size_a_short_settings_row_does_not_grow() {
    let _g = serial();
    text_scale::set_steps(1);
    for row in [Row::new("Wi-Fi").value("Home"), Row::new("Bluetooth").note("On").chevron()] {
        assert_eq!(row.wrap().height(640), row.size().1);
    }
}

#[test]
fn at_the_largest_size_a_settings_row_grows_and_cuts_no_word() {
    let _g = serial();
    text_scale::set_steps(text_scale::step_count() - 1);
    for q in SCALES {
        nonos_toolkit::design::scale::set_scale(q);
        let w = q * 90;
        for row in settings_rows() {
            let base = Rect { x: MARGIN, y: MARGIN, w, h: row.size().1 };
            assert!(!row.whole(base), "unwrapped, {:?} is cut at {q}q", row);
            let tall = row.wrap().height(w);
            assert!(tall > base.h, "{row:?} grows at {q}q");
            let at = Rect { h: tall, ..base };
            assert!(row.wrap().whole(at), "{row:?} whole at {q}q in {tall}");
            let c = drawn(&row.wrap(), at);
            for (x, y) in c.changed(FILL) {
                let inside = (at.x..at.x + at.w).contains(&x) && (at.y..at.y + at.h).contains(&y);
                assert!(inside, "{row:?} drew ({x}, {y}) outside {at:?}");
            }
            // The text stands on more rows of pixels than one line takes.
            let rows: std::collections::BTreeSet<u32> =
                c.changed(FILL).into_iter().map(|p| p.1).collect();
            let plain: std::collections::BTreeSet<u32> =
                drawn(&row, base).changed(FILL).into_iter().map(|p| p.1).collect();
            assert!(rows.len() > plain.len(), "{row:?} stands taller wrapped");
        }
    }
    text_scale::set_steps(1);
}

#[test]
fn a_narrower_wrapped_row_is_never_shorter() {
    let _g = serial();
    for step in [1, text_scale::step_count() - 1] {
        text_scale::set_steps(step);
        for row in settings_rows() {
            let hs: Vec<u32> = (240..=1600).step_by(8).map(|w| row.wrap().height(w)).collect();
            assert!(hs.windows(2).all(|p| p[0] >= p[1]), "{row:?} step {step}: {hs:?}");
            assert!(hs.iter().all(|&h| h >= row.size().1));
        }
    }
    text_scale::set_steps(1);
}

/// One line of body text and the padding over and under a wrapped row's lines.
fn line_and_pad() -> (f32, u32, u32) {
    let px = scale().font(TextRole::Body.px());
    (px, line_height(px).max(0) as u32, scale().px(u32::from(SPACE.sm)))
}

/// The top and bottom rows of pixels a drawing changed.
fn inked(c: &Canvas) -> (u32, u32) {
    let ys = c.changed(FILL).into_iter().map(|p| p.1);
    ys.fold((u32::MAX, 0), |(lo, hi), y| (lo.min(y), hi.max(y)))
}

#[test]
fn a_wrapped_row_is_its_lines_and_a_pad_over_and_under_them() {
    let _g = serial();
    let rows: [(&str, Option<&str>); 3] = [
        ("Show the battery's percentage in the menu bar", None),
        ("Automatically lock the screen", Some("After five minutes with no one at the keyboard")),
        ("Bluetooth", Some("Off")),
    ];
    for step in [1, text_scale::step_count() - 1] {
        text_scale::set_steps(step);
        for q in SCALES {
            nonos_toolkit::design::scale::set_scale(q);
            let (px, lh, pad) = line_and_pad();
            for w in [q * 80, q * 120, q * 300] {
                for (name, note) in rows {
                    let row = match note {
                        Some(n) => Row::new(name).note(n).chevron(),
                        None => Row::new(name),
                    };
                    let base = row.size().1;
                    let col = row.label_rect(Rect { x: 0, y: 0, w, h: base }).w;
                    let label = wrap_hard(name, col, px).len().max(1) as u32;
                    let note = note.map_or(0, |n| wrap_hard(n, col, px).len() as u32);
                    let want = if label <= 1 && note <= 1 {
                        base
                    } else {
                        let gap = if note > 0 { scale().px(LINE_GAP) } else { 0 };
                        base.max(lh * (label + note) + gap + 2 * pad)
                    };
                    assert_eq!(row.wrap().height(w), want, "{row:?} step {step} {q}q {w}");
                }
            }
        }
    }
    text_scale::set_steps(1);
}

#[test]
fn a_wrapped_row_stands_each_line_under_the_last_centred_down_its_box() {
    let _g = serial();
    text_scale::set_steps(text_scale::step_count() - 1);
    let (px, lh, _) = line_and_pad();
    let name = "Show the battery's percentage in the menu bar beside its icon";
    let row = Row::new(name);
    let w = 360;
    let tall = row.wrap().height(w);
    let col = row.label_rect(Rect { x: 0, y: 0, w, h: tall }).w;
    let lines = wrap_hard(name, col, px).len() as u32;
    assert!(lines >= 3, "{lines} lines");
    for extra in [0, 120] {
        let at = Rect { x: MARGIN, y: MARGIN, w, h: tall + extra };
        let (top, bottom) = inked(&drawn(&row.wrap(), at));
        assert!(
            bottom - top >= (lines - 1) * lh,
            "each line a line under the last: {top}..{bottom}"
        );
        let (over, under) = (top - at.y, at.y + at.h - 1 - bottom);
        assert!(over.abs_diff(under) <= lh, "centred: {over} over, {under} under, in {extra} more");
    }
    text_scale::set_steps(1);
}

#[test]
fn a_wrapped_value_stays_in_its_column() {
    let _g = serial();
    text_scale::set_steps(text_scale::step_count() - 1);
    let value = "Connected to the living room speaker and the kitchen one";
    let row = Row::new("Bluetooth").value(value);
    for w in [360, 480, 720] {
        let at = Rect { x: MARGIN, y: MARGIN, w, h: row.wrap().height(w) };
        let label = row.label_rect(at);
        let from = label.x + label.w;
        // The value alone: the label's lane is laid out as before, empty.
        let c = drawn(&Row::new("").value(value).wrap(), at);
        let left = c.changed(FILL).into_iter().map(|p| p.0).min().unwrap_or(u32::MAX);
        assert!(left >= from, "the value's lines start at {left}, left of its column at {from}");
    }
    text_scale::set_steps(1);
}

#[test]
fn a_word_wider_than_its_column_is_not_whole_wrapped() {
    let _g = serial();
    text_scale::set_steps(text_scale::step_count() - 1);
    let row = Row::new("Supercalifragilisticexpialidocious and so on").wrap();
    let at = Rect { x: MARGIN, y: MARGIN, w: 220, h: row.height(220) };
    assert!(!row.whole(at), "a word broken across lines is not drawn whole");
    let fine = Row::new("Short words fit one by one in a narrow column").wrap();
    assert!(fine.whole(Rect { h: fine.height(220), ..at }));
    text_scale::set_steps(1);
}
