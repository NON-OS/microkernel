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

//! Boot to the first user process, on the clock of each kernel. Linux: the
//! boot clock its init reads before anything else runs (src/main.rs).
//! NONOS: its `[BENCH]` marks, `init_enter_userspace` less `kernel_entry`
//! (src/boot/main/core_init/init_core_systems.rs and
//! src/kernel_core/init/entry/microkernel_main.rs), so the origin of its
//! uptime counter drops out. Not the wall time from power on: firmware and
//! the loader come before either clock and are left to another figure.

use std::collections::BTreeMap;

/// The line the init of a Linux guest prints, or why its clock failed.
pub fn line(ms: i64) -> String {
    if ms < 0 {
        format!("LINUX boot first_user_ms: FAIL clock_gettime {ms}")
    } else {
        format!("LINUX boot first_user_ms={ms}")
    }
}

fn bench_mark(line: &str, event: &str) -> Option<u64> {
    let rest = line.trim_end().strip_prefix("[BENCH] ")?;
    let (ms, ev) = rest.split_once(' ')?;
    (ev == event).then(|| ms.parse().ok()).flatten()
}

/// The figure of one boot log, if it holds one: the Linux line, or both
/// NONOS marks in order.
pub fn first_user_ms(log: &str) -> Option<u64> {
    let linux = log
        .lines()
        .find_map(|l| l.trim_end().strip_prefix("LINUX boot first_user_ms=")?.parse().ok());
    if linux.is_some() {
        return linux;
    }
    let entry = log.lines().find_map(|l| bench_mark(l, "kernel_entry"))?;
    let user = log.lines().find_map(|l| bench_mark(l, "init_enter_userspace"))?;
    user.checked_sub(entry)
}

/// Per system: the boots read, the median of the figure by the rule of
/// stats::spread with its range, and the boots that held none. A host run
/// has no boot, so a system none of whose logs holds a figure is left out,
/// and a run with no boot figure at all gets no table.
pub fn table(logs: &[(String, String)]) -> String {
    let mut rows: BTreeMap<&str, (usize, Vec<u64>)> = BTreeMap::new();
    for (label, text) in logs {
        let row = rows.entry(label).or_default();
        row.0 += 1;
        row.1.extend(first_user_ms(text));
    }
    let mut out = String::from(
        "| System | Boots | Kernel entry to first user process, ms, median (range) | Missing |\n\
         |---|---|---|---|\n",
    );
    if rows.values().all(|(_, ms)| ms.is_empty()) {
        return String::new();
    }
    for (label, (read, mut ms)) in rows {
        if ms.is_empty() {
            continue;
        }
        let (mid, _) = crate::stats::spread(&mut ms);
        let (lo, hi) = (ms[0], ms[ms.len() - 1]);
        let lost = read - ms.len();
        out += &format!("| {label} | {read} | {mid} ({lo}-{hi}) | {lost} |\n");
    }
    out
}
