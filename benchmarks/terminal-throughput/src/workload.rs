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

//! The byte streams the throughput is measured on, one per kind of output a
//! terminal is slow at, after the categories terminal benchmarks such as
//! vtebench use: plain text that scrolls, a colour change on every cell,
//! the cursor moved before every cell, wide and combining characters, and
//! lines inside a scroll region. Each is generated from a fixed seed, so
//! every machine and every terminal is fed the same bytes.

/// Columns and rows of the screen every workload is drawn for.
pub const COLS: usize = 120;
pub const ROWS: usize = 40;

/// A linear congruential generator: the stream must be the same on every
/// machine, and no crate is worth adding for that.
pub struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (self.0 >> 33) % n
    }
}

fn printable(r: &mut Lcg) -> u8 {
    b' ' + r.below(95) as u8
}

fn dense_ascii(out: &mut Vec<u8>, r: &mut Lcg) {
    out.extend((0..COLS - 1).map(|_| printable(r)));
    out.extend_from_slice(b"\r\n");
}

fn sgr_churn(out: &mut Vec<u8>, r: &mut Lcg) {
    for _ in 0..COLS - 1 {
        let (fg, bg) = (r.below(256), r.below(256));
        out.extend_from_slice(format!("\x1b[38;5;{fg};48;5;{bg}m").as_bytes());
        out.push(printable(r));
    }
    out.extend_from_slice(b"\x1b[0m\r\n");
}

fn cursor_motion(out: &mut Vec<u8>, r: &mut Lcg) {
    for _ in 0..COLS {
        let (row, col) = (1 + r.below(ROWS as u64), 1 + r.below(COLS as u64));
        out.extend_from_slice(format!("\x1b[{row};{col}H").as_bytes());
        out.push(printable(r));
    }
}

/// Wide CJK characters with a combining acute after every fourth.
fn unicode(out: &mut Vec<u8>, r: &mut Lcg) {
    for i in 0..COLS / 2 - 1 {
        let c = char::from_u32(0x4e00 + r.below(0x5000) as u32).unwrap_or('?');
        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
        if i % 4 == 3 {
            out.extend_from_slice("\u{301}".as_bytes());
        }
    }
    out.extend_from_slice(b"\r\n");
}

fn scroll_region(out: &mut Vec<u8>, r: &mut Lcg) {
    out.extend_from_slice(format!("\x1b[5;{}r\x1b[{};1H", ROWS - 5, ROWS - 5).as_bytes());
    dense_ascii(out, r);
}

/// What one step of a workload appends.
pub type Step = fn(&mut Vec<u8>, &mut Lcg);

/// Each workload: its name and its step.
pub const WORKLOADS: [(&str, Step); 5] = [
    ("dense ascii", dense_ascii),
    ("sgr churn", sgr_churn),
    ("cursor motion", cursor_motion),
    ("unicode", unicode),
    ("scroll region", scroll_region),
];

/// The bytes of workload `step`, steps repeated until at least `size` bytes.
pub fn generate(step: Step, size: usize) -> Vec<u8> {
    let (mut out, mut r) = (Vec::with_capacity(size + 4096), Lcg(0x4e4f_4e4f_5654));
    while out.len() < size {
        step(&mut out, &mut r);
    }
    out
}
