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

//! The proof panel: a row for every program running, with its pid, name,
//! capabilities and the measurement the attestation registry gave it. A
//! program the registry did not measure says so rather than showing zeros.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::{digest_prefix, proof_rows};
use nonos_city::City;

use super::stacked::{sheet_panel, Stacked};
use super::style::*;

const WIDTH: u32 = 620;
const ROW: u32 = 22;
/// Rows the panel shows; past them it says how many more run.
const SHOWN: usize = 16;
/// Digest bytes shown, enough to tell programs apart at a glance.
const DIGEST_BYTES: usize = 8;

/// The panel's width in a window `window` wide: its own, or the window's
/// less its margins where that is less.
pub fn width(window: u32) -> u32 {
    px(WIDTH).min(window.saturating_sub(2 * margin()))
}

/// The panel over `city`, centred: its columns where the panel is its own
/// width, else each program in lines (stacked.rs).
pub fn paint(fb: &mut PaintBuffer, city: &City, sheet: i32) {
    if width(fb.width) < px(WIDTH) {
        return paint_stacked(fb, city, sheet);
    }
    let rows = proof_rows(city);
    let listed = rows.len().min(SHOWN) as u32;
    let h = pad() * 2 + px(56 + ROW * listed.max(1) + 40);
    let w = px(WIDTH);
    let x = fb.width.saturating_sub(w) / 2;
    let y = fb.height.saturating_sub(h) / 2;
    glass(fb, x, y, w, h);
    let (lx, ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Proofs", ink(), body());
    let count = format!("{} running", rows.len());
    fb.text_ttf(lx + off(80), ly + off(2), &count, muted(), small());
    if rows.is_empty() {
        fb.text_ttf(lx, ly + off(30), EMPTY, muted(), small());
    }
    for (i, row) in rows.iter().take(SHOWN).enumerate() {
        let ry = ly + off(30 + (i as u32 * ROW) as i32);
        let (colour, digest) = said(row);
        dot(fb, lx as u32, ry as u32 + px(6), colour);
        fb.text_ttf(lx + off(14), ry, &format!("{}", row.pid), muted(), small());
        fb.text_ttf(lx + off(64), ry, &row.name, ink(), small());
        fb.text_ttf(lx + off(240), ry, &format!("{:#x}", row.caps), muted(), small());
        fb.text_ttf(lx + off(400), ry, &digest, colour, small());
    }
    let foot = ly + off(30 + (listed.max(1) * ROW) as i32 + 8);
    if rows.len() > SHOWN {
        let more = format!("and {} more", rows.len() - SHOWN);
        fb.text_ttf(lx, foot, &more, muted(), small());
    }
    fb.text_ttf(lx, foot + off(20), "I closes", muted(), small());
}

const EMPTY: &str = "No program running that the city has seen";

/// A row's colour and what its measurement says.
fn said(row: &nonos_city::world::ProofRow) -> (u32, alloc::string::String) {
    match &row.digest {
        Some(d) => (ok_ink(), digest_prefix(d, DIGEST_BYTES)),
        None => (muted(), alloc::string::String::from("not measured")),
    }
}

/// The panel as wide as the window allows, each program on lines of its own:
/// its pid and name, then its capabilities and measurement under them.
fn paint_stacked(fb: &mut PaintBuffer, city: &City, sheet: i32) {
    let rows = proof_rows(city);
    let w = width(fb.width);
    let mut lines = Stacked::new(w.saturating_sub(2 * pad()), 30);
    if rows.is_empty() {
        lines.para(0, EMPTY, muted(), None);
    }
    for row in rows.iter().take(SHOWN) {
        let (colour, digest) = said(row);
        lines.para(0, &format!("{}  {}", row.pid, row.name), ink(), Some(colour));
        lines.para(off(14), &format!("{:#x}  {digest}", row.caps), colour, None);
        lines.gap(4);
    }
    lines.gap(4);
    if rows.len() > SHOWN {
        lines.para(0, &format!("and {} more", rows.len() - SHOWN), muted(), None);
    }
    lines.para(0, "I closes", muted(), None);
    let count = format!("{} running", rows.len());
    sheet_panel(fb, w, ("Proofs", &count), &lines, sheet);
}
