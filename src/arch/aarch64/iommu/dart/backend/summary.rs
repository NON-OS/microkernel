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

//! The DART bring-up in one line, kept for the stop notice: when no DART is
//! usable the boot stops, and the band of that stop says why on its own,
//! whatever the log above it still shows.

use core::fmt::Write;

const LEN: usize = 200;

static LINE: spin::Once<([u8; LEN], usize)> = spin::Once::new();

struct Bytes([u8; LEN], usize);

impl Write for Bytes {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let take = s.len().min(LEN - self.1);
        self.0[self.1..self.1 + take].copy_from_slice(&s.as_bytes()[..take]);
        self.1 += take;
        Ok(())
    }
}

/// Keep the summary: counts, then the raw words of the first refused DART.
pub(super) fn keep(counts: [u64; 5], first: Option<(u64, [u32; 3])>) {
    let [described, usable, locked, geometry, unmapped] = counts;
    let mut b = Bytes([0; LEN], 0);
    let _ = write!(
        b,
        "DARTs {described} described, {usable} usable; locked {locked}, \
         geometry {geometry}, unmapped {unmapped}"
    );
    if let Some((base, [p3, p4, protect])) = first {
        let _ = write!(b, "; {base:#x} PARAMS3 {p3:#x} PARAMS4 {p4:#x} PROTECT {protect:#x}");
    }
    LINE.call_once(|| (b.0, b.1));
}

/// The summary, once bring-up ran.
pub fn summary() -> Option<&'static [u8]> {
    LINE.get().map(|(b, n)| &b[..*n])
}
