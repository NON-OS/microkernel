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

//! The ledger under the mark: one 28 px line a check in a column 640 px
//! wide, centred, 56 px below the mark. The label, the value at a tab stop
//! 200 px in, the time, and the state at the right edge as a 10 px square:
//! filled cyan passed, hollow while running, a red cross refused. A line
//! appears when its check starts; nothing is drawn around the lines.

use super::model::{Ledger, Line, Outcome, Status, ARRIVE_MS};
use super::stroke::place;
use super::tone::{bad, fade, faint, label, value};
use crate::display::gop::{fill_rect, get_dimensions};
use crate::display::ink::palette::CYAN;
use crate::display::ink::{at, role_metrics, set, set_width, track, Role};
use crate::display::text::Text;
use nonos_brand_spec::motion::{ease, progress, Curve, ONE};

/// Left and right edges of the ledger column.
pub fn column() -> (u32, u32) {
    let (w, _) = get_dimensions();
    let cw = at(640).min(w);
    ((w - cw) / 2, (w + cw) / 2)
}

/// The top of the first line, 56 px under the zero, and the line height.
/// While checks run the zero stands alone; its foot is 71% down the box.
pub fn rows() -> (u32, u32) {
    let (_, y, _, mh) = place();
    (y + mh * 71 / 100 + at(56), at(28))
}

/// A hash longer than 16 digits, cut to 16 and an ellipsis.
fn short(v: &[u8]) -> Text {
    if v.len() > 16 && v.iter().all(u8::is_ascii_hexdigit) {
        Text::new().push(&v[..16]).push(b"\x85")
    } else {
        Text::new().push(v)
    }
}

/// The state square, `s` on a side, its top left at (x, y).
pub fn state(x: u32, y: u32, s: u32, st: Status, k: u32) {
    let t = at(1).max(1);
    match st {
        Status::Passed => fill_rect(x, y, s, s, fade(CYAN, k)),
        Status::Unchecked => {
            fill_rect(x, y + s / 2, s, t, fade(crate::display::ink::palette::WARN, k))
        }
        Status::Pending | Status::Running => {
            let c = fade(faint(), k);
            fill_rect(x, y, s, t, c);
            fill_rect(x, y + s - t, s, t, c);
            fill_rect(x, y, t, s, c);
            fill_rect(x + s - t, y, t, s, c);
        }
        Status::Refused => {
            for i in 0..s {
                fill_rect(x + i, y + i, t + t / 2, t, fade(bad(), k));
                fill_rect(x + s - 1 - i, y + i, t + t / 2, t, fade(bad(), k));
            }
        }
    }
}

fn line(l: &Ledger, n: &Line, y: u32) {
    let (x0, x1) = column();
    let (lm, vm) = (role_metrics(Role::Label), role_metrics(Role::Value));
    let k = ease(Curve::Settle, progress(n.age_ms, ARRIVE_MS));
    let y = y + at(4) * (ONE - k) / ONE;
    let red = n.status == Status::Refused;
    let tone = |c: u32| fade(if red { bad() } else { c }, k);
    set(x0, y, n.label, Role::Label, tone(label()), track(Role::Label, 80));
    let vy = y + lm.ascent - vm.ascent;
    if !l.compact || red {
        set(x0 + at(200), vy, short(n.value.as_bytes()).as_bytes(), Role::Value, tone(value()), 0);
    }
    let s = at(10);
    /* The square sits on the cap height of the label, centred. */
    let cap = lm.px * 7 / 10;
    state(x1 - s, y + lm.ascent - cap / 2 - s / 2, s, n.status, k);
    let caption = match n.status {
        Status::Passed if !l.compact => Text::new().dec(n.ms as u64).push(b" ms"),
        Status::Unchecked => Text::new().push(b"NOT CHECKED"),
        _ => return,
    };
    let width = set_width(caption.as_bytes(), Role::Value, 0);
    set(x1 - s - at(16) - width, vy, caption.as_bytes(), Role::Value, tone(label()), 0);
}

pub fn draw(l: &Ledger) {
    if l.outcome == Outcome::Verified {
        return super::verdict::verified(l);
    }
    let (top, row) = rows();
    /* The lines reached: every passed one and the one running or refused. */
    let reached = l.lines.iter().rposition(|line| line.status != Status::Pending).map_or(1, |i| {
        (i + 1 + usize::from(l.lines[i].status == Status::Passed)).min(l.lines.len())
    });
    for (i, n) in l.lines.iter().take(reached).enumerate() {
        line(l, n, top + i as u32 * row);
    }
    let end = top + reached as u32 * row;
    match l.outcome {
        Outcome::Refused(_) => super::verdict::refused(l, end + row / 2),
        _ if l.compact => super::verdict::hint(end + row / 2),
        _ => {}
    }
}
