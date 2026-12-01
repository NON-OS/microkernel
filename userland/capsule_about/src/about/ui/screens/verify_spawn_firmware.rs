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

//! The registry's firmware entry, drawn in the capsule rows' columns but as
//! what it is: no mark, since a digest is a measurement and not a check that
//! passed, no pid, since no process holds the one it is filed under, and the
//! moment it was taken in place of whose proof admitted it.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left, mono_left, right, truncate};

use crate::about::data::proofs::firmware::{FIRMWARE_LABEL, FIRMWARE_WHEN};
use crate::about::data::verify::Attested;
use crate::about::format_hex::hex_bytes;

use super::super::kv::row_h;
use super::super::metrics::metrics;
use super::super::mono::valid;
use super::verify_row::mark_w;
use super::verify_spawn_row::{NAME_W, PID_W};

/// The air the pid column keeps on its right, in logical pixels.
const PID_GAP: u32 = 8;

pub(super) fn row(fb: &mut PaintBuffer, x: u32, y: i32, w: u32, a: &Attested) {
    let (m, s, r) = (metrics(), scale(), roles());
    let (name_w, pid_w) = (s.px(NAME_W), s.px(PID_W));
    let top = y + centre_top(0, row_h(), m.body_px);
    let name_x = x + mark_w();
    left(fb, name_x, top, valid(FIRMWARE_LABEL), r.text_2, m.body_px);
    let none = truncate("no process", pid_w.saturating_sub(s.px(PID_GAP)), m.body_px);
    left(fb, name_x + name_w, top, &none, r.muted, m.body_px);
    let mut hex = [0u8; 16];
    let short = hex_bytes(&a.measurement, &mut hex);
    mono_left(fb, name_x + name_w + pid_w, top, valid(short), r.text_2, m.num_px);
    right(fb, x + w, top, valid(FIRMWARE_WHEN), r.muted, m.body_px);
}
