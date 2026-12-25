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

//! The seeds in `corpus/escapes.txt`, decoded.

/// Every seed in the corpus, as bytes.
pub fn seeds() -> Vec<Vec<u8>> {
    include_str!("../corpus/escapes.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(decode)
        .collect()
}

/// One corpus line to bytes: `\e`, `\a`, `\n`, `\r`, `\t`, `\s`, `\\` and
/// `\xHH`; any other byte stands for itself.
pub fn decode(line: &str) -> Vec<u8> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 == b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let (byte, used) = match b[i + 1] {
            b'e' => (0x1B, 2),
            b'a' => (0x07, 2),
            b'n' => (b'\n', 2),
            b'r' => (b'\r', 2),
            b't' => (b'\t', 2),
            b's' => (b' ', 2),
            b'x' => {
                let hex = core::str::from_utf8(&b[i + 2..i + 4]).expect("two hex digits");
                (u8::from_str_radix(hex, 16).expect("two hex digits"), 4)
            }
            other => (other, 2),
        };
        out.push(byte);
        i += used;
    }
    out
}
