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
//! A receipt opened from the city: its seven links, each passed, failed or
//! not checked yet, and a seal drawn only when a checker passed all seven.
//! Up and Down step through the receipts the city keeps, one per program.

use alloc::collections::BTreeMap;
use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::{rows, sealed, Check, Checked, Row};
use nonos_city::City;

use super::stacked::{sheet_panel, Stacked};
use super::style::*;

const WIDTH: u32 = 460;
const ROW: u32 = 22;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

/// The panel's width in a window `window` wide: its own, or the window's
/// less its margins where that is less, where it lays its rows in lines.
pub fn width_in(window: u32) -> u32 {
    width().min(window.saturating_sub(2 * margin()))
}

fn mark(check: &Check) -> (&'static str, u32) {
    match check {
        Check::Passed => ("passed", ok_ink()),
        Check::Failed(_) => ("failed", ember()),
        Check::NotChecked => ("not checked", muted()),
    }
}

fn line(fb: &mut PaintBuffer, x: i32, y: i32, row: &Row) {
    let (word, colour) = mark(&row.check);
    dot(fb, x as u32, y as u32 + px(6), colour);
    fb.text_ttf(x + off(14), y, &format!("L{} {}", row.link, row.name), ink(), small());
    fb.text_ttf(x + off(130), y, word, colour, small());
    fb.text_ttf(x + off(220), y, says(row), muted(), small());
}

/// The `picked` receipt of those `city` keeps, with what a checker reported
/// on each, by receipt id.
pub fn paint(
    fb: &mut PaintBuffer,
    city: &City,
    checks: &BTreeMap<[u8; 32], Checked>,
    (picked, sheet): (usize, i32),
) {
    if width_in(fb.width) < width() {
        return paint_stacked(fb, city, checks, (picked, sheet));
    }
    let h = pad() * 2 + px(56 + ROW * 7 + 40);
    let x = fb.width.saturating_sub(width()) / 2;
    let y = fb.height.saturating_sub(h) / 2;
    glass(fb, x, y, width(), h);
    let (lx, ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Receipt", ink(), body());
    let picked = picked.min(city.receipts.len().saturating_sub(1));
    let Some(receipt) = city.receipts.values().nth(picked) else {
        fb.text_ttf(lx, ly + off(30), NONE, muted(), small());
        return;
    };
    let count = format!("{} of {}", picked + 1, city.receipts.len());
    fb.text_ttf(lx + off(80), ly + off(2), &count, muted(), small());
    let checked = checks.get(&receipt.id);
    for (i, row) in rows(receipt, checked).iter().enumerate() {
        line(fb, lx, ly + off(30 + (i as u32 * ROW) as i32), row);
    }
    let foot = ly + off(30 + (7 * ROW) as i32 + 8);
    match checked.filter(|_| sealed(checked)) {
        Some(c) => {
            let seal = format!("Sealed: every link passed, {} extra axioms", c.extra_axioms);
            chip_filled(fb, lx as u32, foot as u32, &seal, ok_ink());
        }
        None => {
            fb.text_ttf(lx, foot, UNSEALED, muted(), small());
        }
    }
    fb.text_ttf(lx, foot + off(36), KEYS, muted(), small());
}

const NONE: &str = "No receipt yet: a program admitted on this machine hands one in";
const UNSEALED: &str = "Not sealed: a checker has not passed every link";
const KEYS: &str = "Up, Down another receipt  K closes";

/// What a row says: what its checker reported where it failed, else its own words.
fn says(row: &Row) -> &str {
    match &row.check {
        Check::Failed(why) => why.as_str(),
        _ => row.says.as_str(),
    }
}

/// The panel as wide as the window allows, each link on lines of its own:
/// its name and mark, then what it says under them.
fn paint_stacked(
    fb: &mut PaintBuffer,
    city: &City,
    checks: &BTreeMap<[u8; 32], Checked>,
    (picked, sheet): (usize, i32),
) {
    let w = width_in(fb.width);
    let mut lines = Stacked::new(w.saturating_sub(2 * pad()), 30);
    let picked = picked.min(city.receipts.len().saturating_sub(1));
    let receipt = city.receipts.values().nth(picked);
    let mut count = alloc::string::String::new();
    match receipt {
        None => lines.para(0, NONE, muted(), None),
        Some(receipt) => {
            count = format!("{} of {}", picked + 1, city.receipts.len());
            let checked = checks.get(&receipt.id);
            for row in rows(receipt, checked).iter() {
                let (word, colour) = mark(&row.check);
                lines.para(0, &format!("L{} {}  {word}", row.link, row.name), ink(), Some(colour));
                lines.para(off(14), says(row), muted(), None);
                lines.gap(4);
            }
            lines.gap(4);
            match checked.filter(|_| sealed(checked)) {
                Some(c) => {
                    let seal =
                        format!("Sealed: every link passed, {} extra axioms", c.extra_axioms);
                    lines.para(0, &seal, ok_ink(), None);
                }
                None => lines.para(0, UNSEALED, muted(), None),
            }
            lines.gap(8);
            lines.para(0, KEYS, muted(), None);
        }
    }
    sheet_panel(fb, w, ("Receipt", &count), &lines, sheet);
}
