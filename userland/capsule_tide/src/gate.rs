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
//! The Tide gate on a booted development image, built with the `gate`
//! feature only. At start the capsule drives its own service through the
//! the bytes of engine ABI, as a client would. First the machine class
//! (`gate_class`): its set opened as the class keeps it, and its agents.
//! Then R4 (`gate_r4`), where the disk carries the 70B planner. Then the
//! headline: the smallest of the gate Qwen3 models that is
//! larger than the memory of this machine and that the disk carries. Then the
//! stock mix: coder-0.5b, the Q4_K_M of Qwen whose tensors are mostly Q5_0
//! and Q8_0, if the disk carries it. On each it runs the sessions and
//! replays of `gate_run`, and writes on the kernel log what the gate
//! measures: the model against the memory, the tokens per wave, and the
//! determinism rate. A model the disk does not carry is said and skipped.
//! Then each pinned fit against its full model (`gate_fit`). Then it
//! serves as always.

use crate::gate_call::{open_larger, open_tier};
use crate::gate_run::sessions;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::ModelInfo;
use tide_engine::catalogue::Entry;
use tide_engine::service::Service;

/// The stock K_M mixes the gate opens whatever their size.
const STOCK: [&str; 1] = ["coder-0.5b"];

type Opened = Result<(&'static Entry, ModelInfo), (&'static str, i32)>;

pub fn run(host: &mut TideHost, s: &mut Service) {
    let mem = crate::memory::stat().map_or(0, |h| h.mem_total_kb / 1024);
    match host.class {
        Some(class) => crate::gate_class::run(host, s, class, mem),
        None => note(b"[TIDE-GATE] class: none on this machine\n"),
    }
    crate::gate_r4::run(host, s);
    gate(host, s, "larger than memory", mem, |host, s| open_larger(host, s, mem));
    for tier in STOCK {
        gate(host, s, tier, mem, |host, s| open_tier(host, s, tier));
    }
    crate::gate_fit::run(host, s);
}

fn gate(
    host: &mut TideHost,
    s: &mut Service,
    what: &str,
    mem: u64,
    open: impl FnOnce(&mut TideHost, &mut Service) -> Opened,
) {
    let run = open(host, s).and_then(|(entry, info)| {
        let tier = entry.tier;
        note(
            format!(
                "[TIDE-GATE] {tier}: {} bytes, machine memory {mem} MiB, streamed {}\n",
                entry.bytes, info.streamed
            )
            .as_bytes(),
        );
        sessions(host, s, tier, &info, 4)
    });
    if let Err((step, e)) = run {
        note(format!("[TIDE-GATE] {what}: failed at {step}: errno {e}\n").as_bytes());
    }
}
