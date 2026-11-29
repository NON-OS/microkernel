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

//! The panel's lines from a reading and, for rates, the reading before it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::world::reading::Reading;

pub fn lines(now: &Reading, then: Option<(&Reading, u64)>) -> Vec<String> {
    let s = now.totals.at_ms / 1000;
    let (total, free) = now.mem_kb;
    let mut out = Vec::new();
    out.push(String::from("\u{00D8} NONOS  the machine"));
    out.push(String::new());
    out.push(format!("uptime    {}h {:02}m {:02}s", s / 3600, s / 60 % 60, s % 60));
    out.push(format!(
        "memory    {} of {} MiB in use",
        (total - free.min(total)) / 1024,
        total / 1024
    ));
    out.push(format!("capsules  {}", now.capsules.len()));
    let Some((then, span)) = then.filter(|(_, span)| *span > 0) else {
        out.push(String::from("rates     after a second"));
        return out;
    };
    let per_s = |a: u64, b: u64| a.saturating_sub(b) * 1000 / span;
    // As the rail counts it: the ticks every capsule ran over the ticks
    // that passed, a capsule new since then counted from zero.
    let ran: u64 = now
        .capsules
        .iter()
        .map(|c| {
            c.run.saturating_sub(then.capsules.iter().find(|b| b.pid == c.pid).map_or(0, |b| b.run))
        })
        .sum();
    let cpu = (ran * 100).checked_div(now.ticks.saturating_sub(then.ticks)).unwrap_or(0).min(100);
    let (t, p) = (&now.totals, &then.totals);
    out.push(format!("cpu       {cpu}% busy"));
    // Q11 fixed point, in hundredths: 2048 reads as 1.00.
    let [a, b, c] =
        now.load.map(|l| (l * 100 + 1024) / 2048).map(|x| format!("{}.{:02}", x / 100, x % 100));
    out.push(format!("load      {a} {b} {c}"));
    out.push(format!("switches  {} /s", per_s(t.switches, p.switches)));
    out.push(format!("ipc       {} /s", per_s(t.ipc, p.ipc)));
    out.push(format!(
        "network   {} in, {} out /s",
        per_s(t.net_in, p.net_in),
        per_s(t.net_out, p.net_out)
    ));
    out.push(String::new());
    out.push(String::from("busiest by ipc"));
    super::busy::busiest(now, then, span, &mut out);
    out
}
