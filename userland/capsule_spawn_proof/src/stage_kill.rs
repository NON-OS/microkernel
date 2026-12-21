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

//! ADR 0004, condition 1, in the first release: a child group of this
//! capsule, with a stage account of its own, has a thread ask the installer
//! to load `stage_pad` and ends itself while the installer reads and stages
//! for it, a little later each round, 100 rounds (stage_child.rs). After
//! the reap of the group and the drain, the free frames and the kernel heap
//! are those of before, which the `[STAGE] idle` line shows with entries 0.
//! The row has a test capsule holding SpawnBroker stage by itself; the
//! installer alone holds it, and a broker loads only for the sender of a
//! call it serves (attested_parent.rs), so the installer is the broker here.

use std::process::Command;
use std::time::Duration;

use crate::parent::SELF;
use crate::stage_mem::{self as mem, Mem};

const ROUNDS: u64 = 100;
/// The end lands up to SWEEP_MS into the load, STEP_MS later each round:
/// the read of the installer and the 256 stage units lie within it.
const SWEEP_MS: u64 = 600;
const STEP_MS: u64 = 37;
const DRAIN: Duration = Duration::from_secs(10);

/// One round: the group started, ended `delay` ms in, and reaped.
fn round(delay: u64) -> Result<(), String> {
    let status = Command::new(SELF)
        .args(["stage-kill", &delay.to_string()])
        .status()
        .map_err(|e| format!("the child group did not start: {e}"))?;
    match status.code() {
        Some(0) => Ok(()),
        other => Err(format!("the child group ended {other:?}, not by its own end")),
    }
}

pub fn check(before: Mem) -> Result<String, String> {
    if before.cpus < 2 {
        return Err(format!("{} CPU online: the row needs an SMP guest", before.cpus));
    }
    let mut not_back = 0u64;
    for r in 0..ROUNDS {
        round(r.saturating_mul(STEP_MS) % SWEEP_MS)?;
        let after = mem::settle(before, DRAIN).ok_or("MkProcStat gave no header")?;
        not_back += u64::from(!mem::back(before, after));
    }
    let after = mem::now().ok_or("MkProcStat gave no header")?;
    let detail = format!(
        "{ROUNDS} groups ended mid-stage on {} CPUs; free frames {} before, {} after; \
         {not_back} rounds not back after the drain",
        before.cpus, before.free_frames, after.free_frames
    );
    if not_back == 0 {
        Ok(detail)
    } else {
        Err(detail)
    }
}
