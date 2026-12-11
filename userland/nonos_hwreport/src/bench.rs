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

//! The line of a benchmark: one of a fixed set, its result and how many runs it
//! was taken over. Only a figure measured on the machine the report comes
//! from is ever written; the set names what each one measures. The figure is
//! rounded to two significant digits, so it tells a class of machine, not
//! one machine.
//!
//! ```text
//! bench <name> <value> <unit> <runs>
//! ```

use crate::parse_fields::dec;
use crate::sink::Sink;

/// The benchmarks a report can carry, each with the one unit it is in.
pub const KINDS: [(&[u8], &[u8]); 4] = [
    (b"mem-read", b"MB/s"),
    (b"mem-copy", b"MB/s"),
    (b"nvme-seq-read", b"MB/s"),
    (b"tide-wave", b"tok/s"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bench {
    /// An index into KINDS.
    pub kind: usize,
    pub value: u64,
    pub runs: u32,
}

/// The line written to `out`; true if it did not fit or names no kind.
pub fn line(b: &Bench, out: &mut Sink) -> bool {
    let Some((name, unit)) = KINDS.get(b.kind) else { return true };
    out.bytes(b"bench ").bytes(name).bytes(b" ").dec(round(b.value)).bytes(b" ").bytes(unit);
    out.bytes(b" ").dec(u64::from(b.runs)).bytes(b"\n").full()
}

/// `v` rounded to two significant digits, a half rounded up.
pub fn round(v: u64) -> u64 {
    let mut p = 1u64;
    while v / p >= 100 {
        p *= 10;
    }
    let up = u64::from(v % p >= p.div_ceil(2) && p > 1);
    (v / p + up).saturating_mul(p)
}

/// A `bench` line fields after the kind: a known name with its own unit,
/// a decimal value of two significant digits and a run count of at least one.
pub(crate) fn ok(w: &[u8]) -> bool {
    let Some([name, value, unit, runs]) = crate::parse_fields::four(w) else { return false };
    KINDS.iter().any(|(n, u)| *n == name && *u == unit)
        && dec(value).is_some_and(|v| round(v) == v)
        && dec(runs).is_some_and(|r| r >= 1 && r <= u64::from(u32::MAX))
}
