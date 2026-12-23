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
//! A process table as the kernel writes it, for the tests to read.

use city_sense::procstat::{ENTRY_LEN, HEADER_LEN, VERSION};

/// A table as a kernel on two CPUs would write it, its busy ticks half in
/// the kernel: the header, then the entries.
pub fn table(total: u64, busy: u64, procs: &[(u32, u8, &str, u64)]) -> Vec<u8> {
    let mut out = vec![0u8; HEADER_LEN + procs.len() * ENTRY_LEN];
    let put = |b: &mut [u8], at: usize, v: &[u8]| b[at..at + v.len()].copy_from_slice(v);
    put(&mut out, 0, &total.to_ne_bytes());
    put(&mut out, 8, &(procs.len() as u32).to_ne_bytes());
    put(&mut out, 12, &VERSION.to_ne_bytes());
    put(&mut out, 16, &1000u64.to_ne_bytes());
    put(&mut out, 56, &400u64.to_ne_bytes());
    put(&mut out, 128, &2u32.to_ne_bytes());
    put(&mut out, 136, &(busy - busy / 2).to_ne_bytes());
    put(&mut out, 144, &(busy / 2).to_ne_bytes());
    for (i, (pid, state, name, caps)) in procs.iter().enumerate() {
        let at = HEADER_LEN + i * ENTRY_LEN;
        put(&mut out, at, &pid.to_ne_bytes());
        out[at + 4] = *state;
        out[at + 5] = name.len() as u8;
        put(&mut out, at + 16, &caps.to_ne_bytes());
        put(&mut out, at + 40, name.as_bytes());
    }
    out
}
