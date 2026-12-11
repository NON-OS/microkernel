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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The proof panel: a row for every program running, with its pid, name,
//! capabilities and the measurement the attestation registry gave it. A
//! program the registry did not measure says so rather than showing zeros.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::{digest_prefix, proof_rows};
use nonos_city::City;

use super::style::*;

const WIDTH: u32 = 620;
const ROW: u32 = 22;
/// Rows the panel shows; past them it says how many more run.
const SHOWN: usize = 16;
/// Digest bytes shown, enough to tell programs apart at a glance.
const DIGEST_BYTES: usize = 8;

/// The panel over `city`, centred.
pub fn paint(fb: &mut PaintBuffer, city: &City) {
    let rows = proof_rows(city);
    let listed = rows.len().min(SHOWN) as u32;
    let h = pad() * 2 + px(56 + ROW * listed.max(1) + 40);
    let w = px(WIDTH);
    let x = fb.width.saturating_sub(w) / 2;
    let y = fb.height.saturating_sub(h) / 2;
    glass(fb, x, y, w, h);
    let (lx, ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Proofs", INK, body());
    let count = format!("{} running", rows.len());
    fb.text_ttf(lx + off(80), ly + off(2), &count, MUTED, small());
    if rows.is_empty() {
        fb.text_ttf(lx, ly + off(30), "No program running that the city has seen", MUTED, small());
    }
    for (i, row) in rows.iter().take(SHOWN).enumerate() {
        let ry = ly + off(30 + (i as u32 * ROW) as i32);
        let (colour, digest) = match &row.digest {
            Some(d) => (SEALED, digest_prefix(d, DIGEST_BYTES)),
            None => (MUTED, alloc::string::String::from("not measured")),
        };
        dot(fb, lx as u32, ry as u32 + px(6), colour);
        fb.text_ttf(lx + off(14), ry, &format!("{}", row.pid), MUTED, small());
        fb.text_ttf(lx + off(64), ry, &row.name, INK, small());
        fb.text_ttf(lx + off(240), ry, &format!("{:#x}", row.caps), MUTED, small());
        fb.text_ttf(lx + off(400), ry, &digest, colour, small());
    }
    let foot = ly + off(30 + (listed.max(1) * ROW) as i32 + 8);
    if rows.len() > SHOWN {
        let more = format!("and {} more", rows.len() - SHOWN);
        fb.text_ttf(lx, foot, &more, MUTED, small());
    }
    fb.text_ttf(lx, foot + off(20), "I closes", MUTED, small());
}
