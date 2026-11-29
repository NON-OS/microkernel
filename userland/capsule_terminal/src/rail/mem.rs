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

use super::metrics::Proc;
use super::value::Metric;

/// The memory panel's figures. In use is what the kernel has handed out of
/// physical memory, its total less its free, so the kernel's own memory, the
/// screens' buffers and the files held in memory all count: on a machine
/// whose stores live in RAM they are most of what is used, and the processes'
/// resident pages alone read as a nearly empty machine. The total is the
/// kernel's figure from the boot memory map. NONOS has no swap subsystem, so
/// only that figure has no source to report.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mem {
    pub used_kb: Metric<u64>,
    pub total_kb: Metric<u64>,
    pub swap_used_kb: Metric<u64>,
}

impl Mem {
    pub const UNKNOWN: Mem = Mem {
        used_kb: Metric::Unknown,
        total_kb: Metric::Unknown,
        swap_used_kb: Metric::Unsupported,
    };
}

/// A live process table is read with its header; an empty one is a failed
/// read rather than a machine using no memory. A zero total is a memory map
/// the kernel could not read, never a machine with no RAM, and a free figure
/// above the total is no reading: neither claims a size.
pub fn summarize(procs: &[Proc], total_kb: u64, free_kb: u64) -> Mem {
    let total = if total_kb == 0 { Metric::Unknown } else { Metric::Known(total_kb) };
    if procs.is_empty() || total_kb == 0 || free_kb > total_kb {
        return Mem { total_kb: total, ..Mem::UNKNOWN };
    }
    Mem { used_kb: Metric::Known(total_kb - free_kb), total_kb: total, ..Mem::UNKNOWN }
}
