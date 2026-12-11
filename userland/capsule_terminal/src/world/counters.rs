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

//! One read of the process table of the kernel with MkProcStat, which the
//! terminal already calls for its rail, serving both the world and the
//! signboard.

use alloc::vec::Vec;
use core::mem::{offset_of, size_of};

use nonos_libc::{mk_proc_stat, ProcStatEntry, ProcStatHeader};
use nonos_scene::drive::Totals;

use super::reading::{u64_at, Capsule, Reading};
use crate::rail::metrics::MAX_PROCS;

const HEAD: usize = size_of::<ProcStatHeader>();
const ENTRY: usize = size_of::<ProcStatEntry>();

/// The table now, or None when the kernel would not answer.
pub fn read() -> Option<Reading> {
    let mut buf = [0u8; HEAD + MAX_PROCS * ENTRY];
    let n = mk_proc_stat(buf.as_mut_ptr(), MAX_PROCS as u32);
    if n < 0 {
        return None;
    }
    let h = |f: usize| u64_at(&buf, f);
    let mut r = Reading {
        totals: Totals {
            switches: h(offset_of!(ProcStatHeader, context_switches)),
            ipc: h(offset_of!(ProcStatHeader, ipc_messages)),
            at_ms: h(offset_of!(ProcStatHeader, uptime_ms)),
            ..Totals::default()
        },
        ticks: h(offset_of!(ProcStatHeader, total_ticks)),
        mem_kb: (
            h(offset_of!(ProcStatHeader, mem_total_kb)),
            h(offset_of!(ProcStatHeader, mem_free_kb)),
        ),
        load: [0, 8, 16].map(|k| h(offset_of!(ProcStatHeader, load_avg_fixed) + k)),
        capsules: Vec::new(),
    };
    for i in 0..(n as usize).min(MAX_PROCS) {
        let c = Capsule::parse(&buf[HEAD + i * ENTRY..HEAD + (i + 1) * ENTRY]);
        if c.name().starts_with(b"net.") {
            (r.totals.net_in, r.totals.net_out) = (r.totals.net_in + c.rx, r.totals.net_out + c.tx);
        }
        r.totals.busy += c.run;
        r.capsules.push(c);
    }
    r.totals.ticks = r.ticks;
    Some(r)
}
