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

use nonos_scene::encode::{xterm256, Depth, INK};

use super::args::Opts;

const PAPER: [u8; 3] = [0xf2, 0xf3, 0xf7];
const CYAN: [u8; 3] = [0x66, 0xff, 0xff];

fn pen(out: &mut Vec<u8>, depth: Depth, c: [u8; 3]) {
    let s = match depth {
        Depth::True => format!(
            "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m",
            c[0], c[1], c[2], INK[0], INK[1], INK[2]
        ),
        Depth::Ansi256 => format!("\x1b[38;5;{}m\x1b[48;5;232m", xterm256(c)),
        Depth::Mono => String::new(),
    };
    out.extend_from_slice(s.as_bytes());
}

/// The status line on screen row `row`: the wordmark, NØNOS with U+00D8
/// or NONOS where the terminal is ASCII, then `text`.
pub fn line(out: &mut Vec<u8>, o: &Opts, row: usize, cols: usize, text: &str) {
    out.extend_from_slice(format!("\x1b[{};1H\x1b[0m", row + 1).as_bytes());
    pen(out, o.depth, PAPER);
    out.extend_from_slice(b"\x1b[1m N");
    pen(out, o.depth, CYAN);
    out.extend_from_slice(if o.ascii { b"O".as_slice() } else { "\u{d8}".as_bytes() });
    pen(out, o.depth, PAPER);
    out.extend_from_slice(b"NOS\x1b[22m  ");
    let t: String = text.chars().filter(|c| !c.is_control()).take(cols.saturating_sub(9)).collect();
    out.extend_from_slice(t.as_bytes());
    out.extend_from_slice(b"\x1b[K");
}

/// What the status line says: where the inputs come from, the grid, and
/// what the frame cost.
pub fn text(rate: f64, (c, r, d): (usize, usize, &str), build: f64, ms: f64, b: usize) -> String {
    format!(
        "scene, host-side  |  inputs: this Linux host's ctxt {rate:.0}/s, intr, net  |  \
         {c}x{r} {d}  |  build {build:.0} ms, frame {ms:.1} ms, {b} B"
    )
}
