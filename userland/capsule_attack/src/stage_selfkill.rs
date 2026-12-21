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

//! ADR 0004, round 2 condition 4, the test of the later record that lets an
//! application thread stage: for 60 s a thread asks MkCapsuleVerify to take
//! 16 MiB and a sibling kills it partway, round after round. A dying call
//! keeps counting until it is freed, so the calls of this capsule never
//! hold more than two open at once, `Live` and `Dying` together: the heap
//! (the copies of the first release) and the free frames (the runs of the
//! later record) never move past two calls at the bound, and both come
//! back after the drain. The row starts a second application beside it;
//! this capsule can start none, so only its own account is weighed.

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_asker::uptime;
use crate::stage_mem::{self as mem, SLACK_FRAMES, SLACK_HEAP_KB};
use crate::stage_victim::{ready, strike};
use crate::stage_wire::PAD_FRAMES;

const NAME: &[u8] = b"stage-selfkill";
const RUN_MS: u64 = 60_000;
const MAX_ROUNDS: u64 = 20_000;
const SWEEP_MS: u64 = 120;
const STEP_MS: u64 = 11;
const DRAIN_MS: u64 = 45_000;
/// Two calls at the bound: an image, two records and a trailer each.
const TWO_CALLS_KB: u64 = 2 * (16 * 1024 + 2 * 64 + 260);
const TWO_RUNS: u64 = 2 * PAD_FRAMES;

pub fn stage_selfkill() {
    if !crate::stage_wire::stage_lane() {
        return note(
            b"[ATTACK-NOTE] stage-selfkill: not the stage lane, no stage_page, nothing was tried\n",
        );
    }
    if !ready() {
        return note(b"[ATTACK-NOTE] stage-selfkill: no buffer to copy from, nothing was tried\n");
    }
    mem::pause(1_000);
    let Some(before) = mem::now() else {
        return note(b"[ATTACK-NOTE] stage-selfkill: MkProcStat gave no header\n");
    };
    let until = uptime().saturating_add(RUN_MS);
    let (mut rounds, mut stayed, mut top, mut low) = (0u64, 0u64, before, before);
    while uptime() < until && rounds < MAX_ROUNDS {
        let Some(left) = strike(rounds.saturating_mul(STEP_MS) % SWEEP_MS) else { break };
        rounds += 1;
        stayed += u64::from(!left);
        if let Some(m) = mem::now() {
            top.heap_kb = top.heap_kb.max(m.heap_kb);
            low.free_frames = low.free_frames.min(m.free_frames);
        }
    }
    let Some(after) = mem::settle(before, DRAIN_MS) else {
        return note(b"[ATTACK-NOTE] stage-selfkill: MkProcStat gave no header after\n");
    };
    let heap_over = mem::grown_heap_kb(before, top).saturating_sub(TWO_CALLS_KB + SLACK_HEAP_KB);
    let frames_over = mem::lost_frames(before, low).saturating_sub(TWO_RUNS + SLACK_FRAMES);
    marker(b"[ATTACK-NOTE] stage-selfkill: CPUs online ", before.cpus, b"\n");
    marker(
        b"[ATTACK-NOTE] stage-selfkill: heap KiB past two calls at the bound ",
        heap_over,
        b"\n",
    );
    marker(b"[ATTACK-NOTE] stage-selfkill: frames past two runs ", frames_over, b"\n");
    marker(b"[ATTACK-NOTE] stage-selfkill: free frames after the drain ", after.free_frames, b"\n");
    if rounds == 0 {
        return note(b"[ATTACK-NOTE] stage-selfkill: no thread started, nothing was tried\n");
    }
    let held = heap_over == 0 && frames_over == 0 && stayed == 0 && mem::back(before, after);
    if held {
        counted(NAME, b"threads killed in MkCapsuleVerify of 16 MiB for 60 s, never past two calls, all back after", rounds, b"rounds");
    } else {
        escaped_counted(
            NAME,
            b"threads killed in MkCapsuleVerify held past two calls or left heap or frames over",
            rounds,
            b"rounds",
        );
    }
}
