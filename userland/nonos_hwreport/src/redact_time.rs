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

//! Times and dates a log line may not carry, masked by their shape: a clock
//! time `h:mm:ss`, a date `yyyy-mm-dd` or `m/d/yyyy`, and the boot log stamp
//! `t=<ms>`. When a run started, and for how long, tells one boot from
//! another.

/// How many digits start at `at`.
fn digits(line: &[u8], at: usize) -> usize {
    line.get(at..).unwrap_or(&[]).iter().take_while(|b| b.is_ascii_digit()).count()
}

/// Groups of digits with counts in `lens` (each a least and a most), joined
/// by `sep`, at `i`; their length, or 0. The last group takes at most its
/// most and ignores digits after it, so a time glued to more digits is
/// masked rather than missed, and a masked line holds no time.
fn groups(line: &[u8], i: usize, sep: u8, lens: &[(usize, usize)]) -> usize {
    let mut at = i;
    for (n, (least, most)) in lens.iter().enumerate() {
        if n > 0 {
            if line.get(at) != Some(&sep) {
                return 0;
            }
            at += 1;
        }
        let mut d = digits(line, at);
        if n + 1 == lens.len() {
            d = d.min(*most);
        }
        if d < *least || d > *most {
            return 0;
        }
        at += d;
    }
    at - i
}

/// How many bytes from `i` a time or date covers; 0 if none starts there.
pub(crate) fn time_at(line: &[u8], i: usize) -> usize {
    if let Some(stamp) = line.get(i..).and_then(|tail| tail.strip_prefix(b"t=")) {
        let count = digits(stamp, 0);
        if count > 0 {
            return 2 + count;
        }
    }
    let clock = groups(line, i, b':', &[(1, 2), (2, 2), (2, 2)]);
    let iso = groups(line, i, b'-', &[(4, 4), (2, 2), (2, 2)]);
    let us = groups(line, i, b'/', &[(1, 2), (1, 2), (4, 4)]);
    clock.max(iso).max(us)
}
