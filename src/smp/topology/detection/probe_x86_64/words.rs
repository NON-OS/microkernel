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

//! What the probe says on serial. Pure: the host proofs mount this file as
//! it is.

/// What the boot says when the MADT lists no processor: the boot CPU runs
/// alone, and no AP is started on an APIC id the firmware never named.
pub(crate) const ONE_CPU: &[u8] = b"[SMP] one CPU: firmware lists no others";

/// CPUs the firmware lists that are left off: more than NONOS runs, and
/// numbers the interrupt controller's older mode (xAPIC) cannot reach.
/// A processor the firmware's table lists but turned off, and a table that
/// names fewer than the processor counts: said, and the others run.
pub(crate) const TURNED_OFF: &str = "is turned off in the firmware's table (MADT): it is not \
    started, and the others run";
pub(crate) const NAMED_FEWER: &str = "the firmware's table (MADT) names fewer processors than the \
    chip counts: only those it names are started";

pub(crate) const PAST_LIMIT: &str = "CPUs left offline: NONOS runs at most";
pub(crate) const UNREACHABLE: &str = "CPUs left offline: their numbers are past what the \
    interrupt controller's older mode (xAPIC) can reach";
