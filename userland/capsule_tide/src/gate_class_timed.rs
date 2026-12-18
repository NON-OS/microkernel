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
//! The timed runs of a class, after its counts so they do not carry their
//! sessions: each member alone (`[TIDE-SPEED]`), then each member with each
//! of the drafts of the class (`[TIDE-DRAFT]`), then each coder editing a file
//! with and without copy drafts (`[TIDE-COPY]`), then each member asked one
//! request twice (`[TIDE-MEMO]`), then the heap peak of the class and
//! the timed forks of a session cache (`[TIDE-FORK]`), then the line that
//! ends the ladder boot of the class, written whatever came before it.

use crate::gate_copy::copy;
use crate::gate_draft::draft;
use crate::gate_memo::memo;
use crate::gate_speed::speed;
use crate::gate_train::train;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::ModelInfo;
use tide_engine::service::Service;

pub fn run(
    host: &mut TideHost,
    s: &mut Service,
    class: &str,
    members: &[(&str, ModelInfo)],
    drafts: &[(&str, ModelInfo)],
    coders: &[u32],
) {
    for (tier, info) in members {
        let label = format!("class {class} {tier}");
        if let Err((step, e)) = speed(host, s, &label, info) {
            note(format!("[TIDE-SPEED] {label}: failed at {step}: errno {e}\n").as_bytes());
        }
    }
    for (d, dinfo) in drafts {
        for (tier, info) in members {
            let label = format!("class {class} {tier}");
            if let Err((step, e)) = draft(host, s, &label, info, (d, dinfo)) {
                note(
                    format!("[TIDE-DRAFT] {label} with {d}: failed at {step}: errno {e}\n")
                        .as_bytes(),
                );
            }
        }
        for (tier, info) in members.iter().filter(|(_, i)| coders.contains(&i.handle)) {
            let label = format!("class {class} {tier}");
            if let Err((step, e)) = train(host, s, &label, info, dinfo) {
                note(format!("[TIDE-TRAIN] {label}: failed at {step}: errno {e}\n").as_bytes());
                continue;
            }
            let after = format!("class {class} {tier}/night");
            if let Err((step, e)) = draft(host, s, &after, info, (d, dinfo)) {
                note(
                    format!("[TIDE-DRAFT] {after} with {d}: failed at {step}: errno {e}\n")
                        .as_bytes(),
                );
            }
        }
    }
    for (tier, info) in members.iter().filter(|(_, i)| coders.contains(&i.handle)) {
        let label = format!("class {class} {tier}");
        if let Err((step, e)) = copy(host, s, &label, info) {
            note(format!("[TIDE-COPY] {label}: failed at {step}: errno {e}\n").as_bytes());
        }
    }
    for (tier, info) in members {
        let label = format!("class {class} {tier}");
        if let Err((step, e)) = memo(host, s, &label, info) {
            note(format!("[TIDE-MEMO] {label}: failed at {step}: errno {e}\n").as_bytes());
        }
    }
    // The most the heap held at once since it was made, models and every
    // session of the class included: the gate of a class names its heap
    // peak (B-S1, B-S2), which the resident bytes of the engine do not show.
    let heap = nonos_libc::heap_stats();
    note(
        format!(
            "[TIDE-GATE] class {class}: heap peak {} MiB of a heap of {} MiB\n",
            heap.peak >> 20,
            heap.size >> 20
        )
        .as_bytes(),
    );
    crate::gate_fork::fork(class);
    note(format!("[TIDE-GATE] class {class}: timed runs done\n").as_bytes());
}
