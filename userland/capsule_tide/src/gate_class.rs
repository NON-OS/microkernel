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
//! the name of the class, then what the class holds once they have run.

use crate::gate_call::{body, call, open_tier, Nothing};
use crate::gate_run::sessions;
use crate::host::TideHost;
use crate::shares::shares;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use tide_abi::{Op, Status};
use tide_engine::service::Service;
use tide_engine::tiers::{Class, Mode};

pub fn run(host: &mut TideHost, s: &mut Service, class: &Class, mem: u64) {
    let need = class.need_mib().map_or(String::from("unknown"), |n| format!("{n} MiB"));
    note(format!("[TIDE-GATE] class {}: machine memory {mem} MiB, the class needs {need}, {} agents, {} resident\n", class.name, class.agents, class.agents_resident).as_bytes());
    let (mut opened, mut drafts, mut coders) = (Vec::new(), Vec::new(), Vec::new());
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
                // A draft proposes for the others and runs no agents of its own.
                match m.role {
                    "draft" => drafts.push((m.tier, info)),
                    role => {
                        if matches!(role, "coder" | "all") {
                            coders.push(info.handle);
                        }
                        opened.push((m.tier, info));
                    }
                }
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
    let classes: Vec<String> = opened.iter().map(|(_, i)| format!("{:?}", i.cpu_class)).collect();
    match call(s, host, Op::Status, &Nothing, &[]).and_then(|b| body::<Status>(&b)) {
        Ok(st) => note(held(class.name, &st, &classes.join(" ")).as_bytes()),
        Err(e) => note(
            format!("[TIDE-GATE] class {}: failed at status: errno {e}\n", class.name).as_bytes(),
        ),
    }
    crate::gate_class_timed::run(host, s, class.name, &opened, &drafts, &coders);
}

/// What the class holds once its agents have run: its models open once
/// for every session (B1), the cache of each resident agent (B5), the
/// sessions alive against those active and asleep (B8), the bytes the
/// tide read a wave (B3, B6), and the kernels' class (B10).
fn held(name: &str, st: &Status, classes: &str) -> String {
    const MIB: u64 = 1 << 20;
    let resident = u64::from(st.sessions_alive.saturating_sub(st.sessions_asleep)).max(1);
    let per_wave = st.bytes_streamed.checked_div(st.waves).unwrap_or(0);
    format!(
        "[TIDE-GATE] class {name}: {} models open for {} sessions alive, {} active, {} asleep; resident {} MiB; cache {} MiB, {} MiB a resident agent; {} MiB read a wave; kernels {classes}\n",
        st.models_open,
        st.sessions_alive,
        st.sessions_active,
        st.sessions_asleep,
        st.resident_bytes / MIB,
        st.kv_bytes / MIB,
        st.kv_bytes / resident / MIB,
        per_wave / MIB,
    )
}
