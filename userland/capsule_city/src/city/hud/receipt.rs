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

use super::style::*;

const WIDTH: u32 = 460;
const ROW: u32 = 22;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

fn mark(check: &Check) -> (&'static str, u32) {
    match check {
        Check::Passed => ("passed", SEALED),
        Check::Failed(_) => ("failed", EMBER),
        Check::NotChecked => ("not checked", MUTED),
    }
}

fn line(fb: &mut PaintBuffer, x: i32, y: i32, row: &Row) {
    let (word, colour) = mark(&row.check);
    dot(fb, x as u32, y as u32 + px(6), colour);
    fb.text_ttf(x + off(14), y, &format!("L{} {}", row.link, row.name), INK, small());
    fb.text_ttf(x + off(130), y, word, colour, small());
    let says = match &row.check {
        Check::Failed(why) => why.as_str(),
        _ => row.says.as_str(),
    };
    fb.text_ttf(x + off(220), y, says, MUTED, small());
}

/// The `picked` receipt of those `city` keeps, with what a checker reported
/// on each, by receipt id.
pub fn paint(
    fb: &mut PaintBuffer,
    city: &City,
    checks: &BTreeMap<[u8; 32], Checked>,
    picked: usize,
) {
    let h = pad() * 2 + px(56 + ROW * 7 + 40);
    let x = fb.width.saturating_sub(width()) / 2;
    let y = fb.height.saturating_sub(h) / 2;
    glass(fb, x, y, width(), h);
    let (lx, ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Receipt", INK, body());
    let picked = picked.min(city.receipts.len().saturating_sub(1));
    let Some(receipt) = city.receipts.values().nth(picked) else {
        let none = "No receipt yet: a program admitted on this machine hands one in";
        fb.text_ttf(lx, ly + off(30), none, MUTED, small());
        return;
    };
    let count = format!("{} of {}", picked + 1, city.receipts.len());
    fb.text_ttf(lx + off(80), ly + off(2), &count, MUTED, small());
    let checked = checks.get(&receipt.id);
    for (i, row) in rows(receipt, checked).iter().enumerate() {
        line(fb, lx, ly + off(30 + (i as u32 * ROW) as i32), row);
    }
    let foot = ly + off(30 + (7 * ROW) as i32 + 8);
    match checked.filter(|_| sealed(checked)) {
        Some(c) => {
            let seal = format!("Sealed: every link passed, {} extra axioms", c.extra_axioms);
            chip_filled(fb, lx as u32, foot as u32, &seal, SEALED);
        }
        None => {
            fb.text_ttf(
                lx,
                foot,
                "Not sealed: a checker has not passed every link",
                MUTED,
                small(),
            );
        }
    }
    fb.text_ttf(lx, foot + off(36), "Up, Down another receipt  K closes", MUTED, small());
}
