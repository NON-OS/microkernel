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

//! How the ledger ends. Verified: the lines collapse to one, VERIFIED and
//! the real elapsed time, under the whole mark. Refused: under the open
//! ledger, what to do, the code the documentation files it under, and the
//! remedy, in the column. The quiet path: one hint.

use super::lines::{column, rows};
use super::model::Ledger;
use super::tone::{FAINT, LABEL, VALUE, WHITE};
use crate::display::gop::get_dimensions;
use crate::display::ink::palette::BAD;
use crate::display::ink::{at, role_metrics, set, set_width, track, Role};
use crate::display::text::Text;

pub fn verified(l: &Ledger) {
    let (w, _) = get_dimensions();
    /* Under the whole tile, which only the verified mark shows. */
    let (_, y, _, mh) = super::stroke::place();
    let top = y + mh + at(56);
    let ms = l.elapsed_ms;
    let digits = [b'0' + (ms / 100 % 10) as u8, b'0' + (ms / 10 % 10) as u8];
    let t = Text::new().push(b" \xB7 ").dec((ms / 1000) as u64).push(b".").push(&digits);
    let t = t.push(b" s");
    let tr = track(Role::Verified, 120);
    let vw = set_width(b"VERIFIED", Role::Verified, tr) + tr as u32 / 64;
    let tw = set_width(t.as_bytes(), Role::Time, 0);
    let x = w / 2 - (vw + tw) / 2;
    set(x, top, b"VERIFIED", Role::Verified, WHITE, tr);
    let (va, ta) = (role_metrics(Role::Verified).ascent, role_metrics(Role::Time).ascent);
    set(x + vw, top + va - ta, t.as_bytes(), Role::Time, LABEL, 0);
}

/// `s` broken at spaces into lines no wider than `width` in role `r`,
/// at most `max` of them, drawn `row` apart from `y`.
fn wrapped(x: u32, y: u32, width: u32, s: &[u8], row: u32, max: u32) {
    let (mut start, mut n) = (0usize, 0u32);
    while start < s.len() && n < max {
        let mut end = s.len();
        while set_width(&s[start..end], Role::Value, 0) > width {
            match s[start..end].iter().rposition(|&c| c == b' ') {
                Some(p) if p > 0 => end = start + p,
                _ => break,
            }
        }
        set(x, y + n * row, &s[start..end], Role::Value, VALUE, 0);
        start = end + usize::from(end < s.len());
        n += 1;
    }
}

pub fn refused(l: &Ledger, y: u32) {
    let (x0, x1) = column();
    let (_, row) = rows();
    set(x0, y, b"WHAT TO DO", Role::Label, BAD, track(Role::Label, 80));
    let vy = y + role_metrics(Role::Label).ascent - role_metrics(Role::Value).ascent;
    let cw = set_width(l.code, Role::Value, 0);
    set(x1 - cw, vy, l.code, Role::Value, FAINT, 0);
    wrapped(x0, y + row, x1 - x0, l.remedy, row, 3);
}

pub fn hint(y: u32) {
    let (x0, _) = column();
    let s = b"ANY KEY FOR DETAILS AND BOOT OPTIONS";
    set(x0, y, s, Role::Telemetry, FAINT, track(Role::Telemetry, 40));
}
