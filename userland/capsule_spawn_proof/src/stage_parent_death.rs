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

//! ADR 0004, C2 of the fourth review: in a child group of this capsule a
//! thread asks the installer to load `stage_pad` and a sibling kills that
//! sender thread partway, at a later point each round so the kills fall on
//! the stage unit yields and just before the start of step 12, 100 rounds
//! (stage_child.rs). The installer loads for the sender as its attested
//! parent, so each round ends EPERM (the parent attested again at step 11,
//! or refused in the hold that adds the child) or with a child whose parent
//! is live or init. A child linked to a parent already gone is never
//! reparented: it stays in the process table under a dead parent, which
//! the table read after each round finds. This capsule is no workbench
//! member, so the label half of the row is not reached here.

use std::process::Command;
use std::time::Duration;

use crate::parent::SELF;
use crate::stage_mem::{self as mem, Mem};

const ROUNDS: u64 = 100;
/// The kill lands up to SWEEP_MS into the load, STEP_MS later each round.
const SWEEP_MS: u64 = 600;
const STEP_MS: u64 = 13;
/// Time for init to reap a child it was given, before the table is read.
const REAP: Duration = Duration::from_millis(300);

fn round(delay: u64) -> Result<usize, String> {
    let status = Command::new(SELF)
        .args(["stage-sender", &delay.to_string()])
        .status()
        .map_err(|e| format!("the child group did not start: {e}"))?;
    if status.code() != Some(0) {
        return Err(format!(
            "the child group ended {:?}: its sender was not killed",
            status.code()
        ));
    }
    std::thread::sleep(REAP);
    mem::orphans().ok_or_else(|| "MkProcStat gave no table".to_string())
}

pub fn check(before: Mem) -> Result<String, String> {
    if before.cpus < 2 {
        return Err(format!("{} CPU online: the row needs an SMP guest", before.cpus));
    }
    let mut orphaned = 0usize;
    for r in 0..ROUNDS {
        orphaned = orphaned.saturating_add(round(r.saturating_mul(STEP_MS) % SWEEP_MS)?);
    }
    let detail = format!(
        "{ROUNDS} senders killed mid-stage on {} CPUs; stage_pad children under a dead parent \
         {orphaned}",
        before.cpus
    );
    if orphaned == 0 {
        Ok(detail)
    } else {
        Err(detail)
    }
}
