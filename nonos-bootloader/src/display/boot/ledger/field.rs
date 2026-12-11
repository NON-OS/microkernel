// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The field: black, the shared frame grid of nonos-brand-spec (grid.rs):
//! twelve equal columns divided by hairlines inside the margins, a
//! registration cross at each corner of the margin frame, and the one
//! telemetry row, in capitals, above the bottom margin. Every length is
//! given at 1080 lines and scales with the height.

use super::model::Ledger;
use super::tone::{FAINT, HAIRLINE, REGISTER};
use crate::display::gop::{fill_rect, get_dimensions, vline};
use crate::display::ink::{at, role_metrics, set, track, Role};
use nonos_brand_spec::grid::frame::{
    edge, COLUMNS, MARGIN, MARK_ARM, TELEMETRY_RISE, TELEMETRY_TRACKING_MILLI,
};

pub fn draw(l: &Ledger) {
    let (w, h) = get_dimensions();
    let m = at(MARGIN);
    let t = at(1).max(1);
    for i in 0..=COLUMNS {
        vline(edge(i, w, h).min(w - 1), 0, h, HAIRLINE);
    }
    let arm = at(MARK_ARM);
    for cx in [m, w - m] {
        for cy in [m, h - m] {
            fill_rect(cx - arm / 2, cy - t / 2, arm, t, REGISTER);
            fill_rect(cx - t / 2, cy - arm / 2, t, arm, REGISTER);
        }
    }
    /* Telemetry: its baseline TELEMETRY_RISE above the bottom margin. */
    let src = l.telemetry.as_bytes();
    let mut caps = [0u8; 128];
    let n = src.len().min(caps.len());
    for (c, s) in caps.iter_mut().zip(&src[..n]) {
        *c = s.to_ascii_uppercase();
    }
    let base = (h - m).saturating_sub(at(TELEMETRY_RISE));
    let y = base.saturating_sub(role_metrics(Role::Telemetry).ascent);
    let tr = track(Role::Telemetry, TELEMETRY_TRACKING_MILLI);
    set(m, y, &caps[..n], Role::Telemetry, FAINT, tr);
}
