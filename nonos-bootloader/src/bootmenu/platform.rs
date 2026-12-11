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

//! The platform as the checks of the loader found it before the menu: four facts
//! as mono label and value pairs, two to a row, then the kind of disk this
//! boot started from on a row of its own.

use super::colors;
use super::layout::Layout;
use crate::display::ink::palette::CYAN;
use crate::display::ink::{label, label_width, metrics, Style};
use crate::loader::file::BootDevice;
use crate::security::{SecurityContext, SecurityPolicy};

pub(super) fn draw_platform(l: &Layout, s: &SecurityContext, boot: BootDevice) {
    let floor: (&[u8], u32) = match SecurityPolicy::from_build() {
        SecurityPolicy::Hardened => (b"HARDENED", CYAN),
        SecurityPolicy::Standard => (b"STANDARD", colors::text()),
        SecurityPolicy::Development => (b"DEVELOPMENT", colors::refused()),
    };
    let facts: [(&[u8], &[u8], u32); 4] = [
        (
            b"SECURE BOOT",
            if s.secure_boot_enabled { b"ON" } else { b"OFF" },
            on(s.secure_boot_enabled),
        ),
        (
            b"TPM 2.0",
            if s.measured_boot_active { b"MEASURING" } else { b"NOT FOUND" },
            on(s.measured_boot_active),
        ),
        (
            b"ROLLBACK",
            if s.tpm_counter_ok { b"TPM COUNTER" } else { b"NO COUNTER" },
            on(s.tpm_counter_ok),
        ),
        (b"BUILD FLOOR", floor.0, floor.1),
    ];
    let line = metrics(Style::Mono).line + 2 * l.u;
    let (second, rows) = grid(l.col_w, l.u);
    for (i, (name, value, color)) in facts.iter().enumerate() {
        let i = i as u32;
        let (x, row) = match second {
            Some(x2) => (l.col_x + (i % 2) * x2, i / 2),
            None => (l.col_x, i),
        };
        let y = l.platform_y + row * line;
        label(x, y, name, colors::muted());
        label(x + label_width(b"SECURE BOOT") + 3 * l.u, y, value, *color);
    }
    /* A stick and the disk installed from it show the same menu; this tells them apart. */
    let y = l.platform_y + (rows - 1) * line;
    label(l.col_x, y, b"STARTING FROM", colors::muted());
    label(l.col_x + label_width(b"STARTING FROM") + 3 * l.u, y, boot.label(), colors::text());
}

/// Where the second column of facts starts, from the left of the column, and how
/// many rows the panel takes. The second column starts at the middle, or
/// later when a first column value is longer; when the two cannot share a
/// row without touching, every fact takes its own row. The widest value each
/// fact can show decides, so the panel has one shape on every machine.
pub(super) fn grid(col_w: u32, u: u32) -> (Option<u32>, u32) {
    let value_x = label_width(b"SECURE BOOT") + 3 * u;
    let wide =
        |values: &[&[u8]]| values.iter().map(|v| value_x + label_width(v)).max().unwrap_or(0);
    let first = wide(&[b"OFF", b"TPM COUNTER", b"NO COUNTER"]);
    let second = wide(&[b"MEASURING", b"NOT FOUND", b"HARDENED", b"STANDARD", b"DEVELOPMENT"]);
    let x2 = (col_w / 2).max(first + 4 * u);
    if x2 + second <= col_w {
        (Some(x2), 3)
    } else {
        (None, 5)
    }
}

fn on(b: bool) -> u32 {
    if b {
        CYAN
    } else {
        colors::warning()
    }
}
