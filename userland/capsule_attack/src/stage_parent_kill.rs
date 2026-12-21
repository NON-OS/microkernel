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

//! ADR 0004, C4 of the fourth review: for 60 s a thread of this capsule
//! asks the installer to load `stage_pad` (16 MiB) and a sibling kills it
//! while the installer reads and stages for it, a later point each round.
//! The installer stages for its attested parent, so a parent that died
//! mid-stage must leave nothing charged: the step 11 attest refuses it and
//! the run is zeroed and freed. The free frames never dip past two open
//! entries, the copy of the installer and a child, and come back after the
//! drain with the kernel heap; the asker meanwhile has every installer call
//! answered, as a shell launch beside it would be (stage_asker.rs).

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::{mk_kill, WorkerSeat};

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_asker::{self as asker, reaped, uptime};
use crate::stage_mem::{self as mem, SLACK_FRAMES};
use crate::stage_wire::{self as wire, PAD, PAD_FRAMES};

const NAME: &[u8] = b"stage-parent-kill";
const RUN_MS: u64 = 60_000;
/// The kill lands this many ms into a load at most, STEP_MS later each
/// round: the read of the installer and the 256 stage units lie within it.
const SWEEP_MS: u64 = 600;
const STEP_MS: u64 = 37;
const MAX_ROUNDS: u64 = 10_000;
const LOAD_MS: u64 = 30_000;
const DRAIN_MS: u64 = 45_000;
const SIGKILL: u64 = 9;
/// Two entries of the account, the copy the installer reads and a child.
const DIP_FRAMES: u64 = 4 * PAD_FRAMES + SLACK_FRAMES;

static SENDER: WorkerSeat = WorkerSeat::new();
static PORT: AtomicU64 = AtomicU64::new(0);

fn send(_: usize) {
    let _ = wire::load(PORT.load(Ordering::Acquire), PAD, b"", LOAD_MS);
}

fn say(what: &[u8], value: u64) {
    marker(what, value, b"\n");
}

pub fn stage_parent_kill() {
    let Some(port) = wire::installer() else {
        return note(b"[ATTACK-NOTE] stage-parent-kill: no installer in this image\n");
    };
    PORT.store(port, Ordering::Release);
    let warm = wire::load(port, PAD, b"", LOAD_MS);
    if warm <= 0 {
        return say(
            b"[ATTACK-NOTE] stage-parent-kill: stage_pad not loaded, nothing was tried, errno ",
            warm.unsigned_abs(),
        );
    }
    mem::pause(2_000);
    let Some(before) = mem::now() else {
        return note(b"[ATTACK-NOTE] stage-parent-kill: MkProcStat gave no header\n");
    };
    if !asker::start(port) {
        return note(b"[ATTACK-NOTE] stage-parent-kill: no asker thread, nothing was tried\n");
    }
    let until = uptime().saturating_add(RUN_MS);
    let (mut rounds, mut low, mut stayed) = (0u64, before.free_frames, false);
    while uptime() < until && rounds < MAX_ROUNDS {
        let Ok(tid) = SENDER.spawn(send, 0) else { break };
        mem::pause(rounds.saturating_mul(STEP_MS) % SWEEP_MS);
        let _ = mk_kill(u64::from(tid), SIGKILL);
        stayed |= !reaped(&SENDER);
        low = mem::now().map_or(low, |m| low.min(m.free_frames));
        rounds += 1;
    }
    let asked = asker::stop();
    let Some(after) = mem::settle(before, DRAIN_MS) else {
        return note(b"[ATTACK-NOTE] stage-parent-kill: MkProcStat gave no header after\n");
    };
    let dip = before.free_frames.saturating_sub(low);
    let unanswered = asked.map_or(u64::MAX, |(lost, _)| lost);
    say(b"[ATTACK-NOTE] stage-parent-kill: CPUs online ", before.cpus);
    say(b"[ATTACK-NOTE] stage-parent-kill: free frames before ", before.free_frames);
    say(b"[ATTACK-NOTE] stage-parent-kill: free frames after the drain ", after.free_frames);
    say(b"[ATTACK-NOTE] stage-parent-kill: deepest dip in frames ", dip);
    say(b"[ATTACK-NOTE] stage-parent-kill: installer asks unanswered ", unanswered);
    if rounds == 0 {
        return note(b"[ATTACK-NOTE] stage-parent-kill: no round ran, nothing was tried\n");
    }
    if !stayed && dip <= DIP_FRAMES && mem::back(before, after) && unanswered == 0 {
        counted(NAME, b"senders killed mid-stage of 16 MiB for 60 s left frames, heap and installer asks whole after", rounds, b"rounds");
    } else {
        escaped_counted(
            NAME,
            b"senders killed mid-stage left frames, heap, a dip, a thread or an ask behind over",
            rounds,
            b"rounds",
        );
    }
}
