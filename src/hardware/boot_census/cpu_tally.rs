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

//! The CPUs in the verdict of the census: how many the kernel sets out to run,
//! and their line (cpu_line.rs) counted with the device rows. Pure, so
//! `hwreport_proofs` runs it.

use super::rule::Tally;

/// How many CPUs the kernel sets out to run: of the `found`, at most the
/// `chosen` of kernel setup, and the boot CPU alone when it `starts` no other.
pub(super) fn planned(found: usize, chosen: usize, starts: bool) -> usize {
    if starts {
        found.min(chosen)
    } else {
        1
    }
}

/// `t` with the line of the CPUs counted.
pub(super) fn with_cpus(t: Tally, up: bool) -> Tally {
    match up {
        true => Tally { up: t.up + 1, ..t },
        false => Tally { missing: t.missing + 1, ..t },
    }
}
