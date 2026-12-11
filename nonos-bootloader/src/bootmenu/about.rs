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

//! Under the list: what the selected entry does, and whether this machine
//! meets what its policy will require.

use super::colors;
use super::entries::ENTRIES;
use super::layout::Layout;
use super::ready::{missing, policy_of};
use crate::display::ink::palette::CYAN;
use crate::display::ink::{dot, draw_wrapped, label, label_width, metrics, Style};
use crate::display::text::Text;
use crate::security::SecurityContext;

/// Lines the sentence of the selected entry may take, and its spec under it.
const ABOUT_LINES: u32 = 2;
const SPEC_LINES: u32 = 2;

/// The height the block under the list takes, whichever entry is selected:
/// the sentence, the spec, and the readiness line.
pub(super) fn about_height(u: u32) -> u32 {
    let (body, mono) = (metrics(Style::Body), metrics(Style::Mono));
    body.line * ABOUT_LINES + 2 * u + mono.line * SPEC_LINES + 4 * u + mono.line
}

pub(super) fn draw_about(l: &Layout, sel: usize, sec: &SecurityContext) {
    let u = l.u;
    let e = &ENTRIES[sel];
    let y = draw_wrapped(
        l.col_x,
        l.about_y,
        l.col_w,
        e.about,
        Style::Body,
        colors::text(),
        ABOUT_LINES,
    );
    let y = draw_spec(l, y + 2 * u, e.spec);
    let Some(policy) = policy_of(e.action) else { return };
    let m = missing(sec, policy);
    let y = y.max(l.about_y + about_height(u) - metrics(Style::Mono).line);
    let room = l.col_w.saturating_sub(dot_room(u));
    let (t, color) = if m.len != 0 {
        (refused(&m.names[..m.len], room), colors::refused())
    } else if sec.umip_available == Some(false) {
        (Text::new().push(b"UMIP UNAVAILABLE"), colors::refused())
    } else {
        (Text::new().push(b"READY ON THIS MACHINE"), CYAN)
    };
    let d = dot(l.col_x, y, Style::Mono, color);
    label(l.col_x + d + 2 * u, y, t.as_bytes(), color);
}

/// The spec as a mono label, folded after a middle dot when the column is
/// too narrow for one line. Returns the row under it.
fn draw_spec(l: &Layout, y: u32, spec: &[u8]) -> u32 {
    let line = metrics(Style::Mono).line;
    if spec.is_empty() {
        return y;
    }
    let (first, rest) = fold(spec, l.col_w);
    label(l.col_x, y, first, colors::muted());
    if rest.is_empty() {
        return y + line;
    }
    label(l.col_x, y + line, rest, colors::muted());
    y + line * SPEC_LINES
}

/// `spec` cut after the last " \xB7 " whose head fits `w`, the separator
/// dropped; the whole of it when it fits, or when no cut does.
fn fold(spec: &[u8], w: u32) -> (&[u8], &[u8]) {
    if label_width(spec) <= w {
        return (spec, b"");
    }
    let sep = b" \xB7 ";
    let cuts = (0..spec.len().saturating_sub(sep.len())).filter(|&i| spec[i..].starts_with(sep));
    cuts.rev()
        .find(|&i| label_width(&spec[..i]) <= w)
        .map_or((spec, b""), |i| (&spec[..i], &spec[i + sep.len()..]))
}

/// The room the status dot and its gap take before the words.
fn dot_room(u: u32) -> u32 {
    (metrics(Style::Mono).px / 2).max(6) + 2 * u
}

/// REFUSED HERE: NO and as many of `names` as fit in `room`, the rest
/// counted as +N MORE, so the line never runs past the column.
fn refused(names: &[&[u8]], room: u32) -> Text {
    let line = |shown: usize| {
        let mut t = Text::new().push(b"REFUSED HERE: NO ");
        for (i, name) in names[..shown].iter().enumerate() {
            t = t.push(if i == 0 { b"" } else { b", " });
            t = name.iter().fold(t, |t, &b| t.push(&[b.to_ascii_uppercase()]));
        }
        if shown < names.len() {
            t = t
                .push(if shown == 0 { b"" } else { b" " })
                .push(b"+")
                .dec((names.len() - shown) as u64);
            t = t.push(b" MORE");
        }
        t
    };
    (0..=names.len()).rev().map(line).find(|t| label_width(t.as_bytes()) <= room).unwrap_or(line(0))
}
