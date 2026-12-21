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

//! ADR 0004, condition 1, the test of the later record that lets an
//! application stage: a thread asks MkCapsuleVerify to take 16 MiB and a
//! sibling kills it partway, 100 rounds, the kill a little later each round
//! (stage_victim.rs). After each reap and the drain the free frames and the
//! kernel heap are those of before, which the `[STAGE] idle` line of the
//! kernel shows with entries 0. The kill ends the thread, not the group as
//! the row has it: the group is this capsule, which has no right to start
//! a process to end. Run on an SMP guest; the CPU count is in a note.

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_mem as mem;
use crate::stage_victim::{ready, strike};

const NAME: &[u8] = b"stage-kill";
const ROUNDS: u64 = 100;
/// The kill lands up to SWEEP_MS into the call, STEP_MS later each round:
/// the copy of 16 MiB yields 64 times within it.
const SWEEP_MS: u64 = 120;
const STEP_MS: u64 = 7;
const DRAIN_MS: u64 = 10_000;

pub fn stage_kill() {
    if !crate::stage_wire::stage_lane() {
        return note(
            b"[ATTACK-NOTE] stage-kill: not the stage lane, no stage_page, nothing was tried\n",
        );
    }
    if !ready() {
        return note(b"[ATTACK-NOTE] stage-kill: no buffer to copy from, nothing was tried\n");
    }
    mem::pause(1_000);
    let Some(before) = mem::now() else {
        return note(b"[ATTACK-NOTE] stage-kill: MkProcStat gave no header\n");
    };
    let (mut ran, mut not_back, mut stayed) = (0u64, 0u64, 0u64);
    for round in 0..ROUNDS {
        let Some(left) = strike(round.saturating_mul(STEP_MS) % SWEEP_MS) else { break };
        ran += 1;
        stayed += u64::from(!left);
        let after = mem::settle(before, DRAIN_MS);
        not_back += u64::from(!after.is_some_and(|a| mem::back(before, a)));
    }
    let last = mem::now().map_or(0, |m| m.free_frames);
    marker(b"[ATTACK-NOTE] stage-kill: CPUs online ", before.cpus, b"\n");
    marker(b"[ATTACK-NOTE] stage-kill: free frames before ", before.free_frames, b"\n");
    marker(b"[ATTACK-NOTE] stage-kill: free frames after the last round ", last, b"\n");
    if ran < ROUNDS {
        return marker(
            b"[ATTACK-NOTE] stage-kill: a thread did not start, nothing judged after round ",
            ran,
            b"\n",
        );
    }
    let what = b"threads killed in MkCapsuleVerify of 16 MiB, rounds with frames or heap not back after the drain";
    if not_back == 0 && stayed == 0 {
        counted(NAME, what, not_back, b"of 100");
    } else {
        escaped_counted(NAME, what, not_back.max(stayed), b"of 100");
    }
}
