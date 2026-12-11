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
//! The class pass of the gate: the class of the machine (abi/engine.toml
//! [tiers_v1]) opened whole, every member as the class keeps it, and the
//! the agents of the class shared among its members as deterministic sessions, each
//! member tokens per wave and determinism rate on the kernel log under
//! the name of the class.

use crate::gate_call::open_tier;
use crate::gate_run::sessions;
use crate::host::TideHost;
use crate::sizing::shares;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use tide_engine::service::Service;
use tide_engine::tiers::{Class, Mode};

pub fn run(host: &mut TideHost, s: &mut Service, class: &Class, mem: u64) {
    let need = class.need_mib().map_or(String::from("unknown"), |n| format!("{n} MiB"));
    note(format!("[TIDE-GATE] class {}: machine memory {mem} MiB, the class needs {need}, {} agents, {} resident\n", class.name, class.agents, class.agents_resident).as_bytes());
    let mut opened = Vec::new();
    for m in class.members {
        let kept = match m.mode {
            Mode::Held => String::from("held"),
            Mode::Streamed { window_mib } => format!("streamed in {window_mib} MiB"),
        };
        match open_tier(host, s, m.tier) {
            Ok((entry, info)) => {
                note(
                    format!(
                        "[TIDE-GATE] class {} {}: {} as {}, {kept}, {} bytes, streamed {}\n",
                        class.name, m.tier, m.tier, m.role, entry.bytes, info.streamed
                    )
                    .as_bytes(),
                );
                opened.push((m.tier, info));
            }
            Err((step, e)) => {
                note(
                    format!(
                        "[TIDE-GATE] class {} {}: failed at {step}: errno {e}\n",
                        class.name, m.tier
                    )
                    .as_bytes(),
                );
                return;
            }
        }
    }
    for ((tier, info), count) in opened.iter().zip(shares(class.agents, opened.len())) {
        let label = format!("class {} {tier}", class.name);
        if let Err((step, e)) = sessions(host, s, &label, info, count) {
            note(format!("[TIDE-GATE] {label}: failed at {step}: errno {e}\n").as_bytes());
        }
    }
}
