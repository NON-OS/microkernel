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

//! The bytes of a `[CAP-DENY]` line as the console is given them, pure: at
//! most MAX, the last one `~` when the line was longer, and each control
//! byte `?`, so a name a caller chose cannot move the cursor, end the line
//! or write a second one. Held in kernel_proofs (cap_deny_line_tests).

pub(crate) const MAX: usize = 240;

/// `line` cleaned into `out`; the length written.
pub(crate) fn clean(line: &[u8], out: &mut [u8; MAX]) -> usize {
    let n = line.len().min(MAX);
    for (o, &b) in out.iter_mut().zip(&line[..n]) {
        *o = if b < 0x20 || b == 0x7f { b'?' } else { b };
    }
    if line.len() > MAX {
        out[MAX - 1] = b'~';
    }
    n
}
