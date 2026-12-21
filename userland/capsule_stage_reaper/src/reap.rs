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

//! The broker kill. It waits until the attack capsule and `spawn_proof`,
//! whose stage tests load through the installer, have ended; asks the
//! installer for a load of `stage_pad` from a thread of its own; and once
//! the free frames fall half a run, the run claimed, kills the installer.
//! The free count only times the kill: after it, the frames come back with
//! the address space of the installer whatever the books did, so this side
//! claims nothing of them. The note names the pid the lane matches against
//! the orphan line of the kernel.

use nonos_libc::{mk_idle_ms, mk_kill, mk_uptime_ms, WorkerSeat};

use crate::line::{marker, note};
use crate::{procs, wire};

const SIGKILL: u64 = 9;
/// The frames of one run of `stage_pad`.
const PAD_FRAMES: u64 = 4_096;
const LOAD_MS: u64 = 60_000;
/// How long the other stage tests may take to appear, and to end.
const APPEAR_MS: u64 = 60_000;
const END_MS: u64 = 30 * 60_000;
const CLAIM_MS: u64 = 30_000;
const DRAIN_MS: u64 = 20_000;
const POLL_MS: u64 = 500;
const OTHERS: [&[u8]; 2] = [b"attack", b"spawn_proof"];

static ASKER: WorkerSeat = WorkerSeat::new();

fn now() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(0)
}

fn ask(port: usize) {
    let _ = wire::load(port as u64, wire::PAD, LOAD_MS);
}

/// True once the other stage tests ran and ended, or never appeared.
fn others_done() -> bool {
    let start = now();
    let mut seen = false;
    loop {
        let Some(running) = procs::any_running(&OTHERS) else { return false };
        seen |= running;
        let waited = now().saturating_sub(start);
        if (!running && (seen || waited >= APPEAR_MS)) || waited >= END_MS {
            return !running;
        }
        let _ = mk_idle_ms(POLL_MS);
    }
}

/// Poll the free frames until they fall half a run under `before`.
fn claimed(before: u64) -> bool {
    let until = now().saturating_add(CLAIM_MS);
    while now() < until {
        match procs::free_frames() {
            Some(free) if before.saturating_sub(free) >= PAD_FRAMES / 2 => return true,
            Some(_) => {
                let _ = mk_idle_ms(1);
            }
            None => return false,
        }
    }
    false
}

pub fn run() {
    let Some((port, pid)) = wire::installer() else {
        return note(b"[ATTACK-NOTE] stage-broker-kill: no installer, nothing was tried\n");
    };
    if !others_done() {
        return note(b"[ATTACK-NOTE] stage-broker-kill: the other stage tests never ended, nothing was tried\n");
    }
    // Grows the heap the installer reads into, so the baseline holds it.
    let _ = wire::load(port, wire::PAD, LOAD_MS);
    let Some(before) = procs::free_frames() else {
        return note(
            b"[ATTACK-NOTE] stage-broker-kill: MkProcStat gave no header, nothing was tried\n",
        );
    };
    let Ok(port_arg) = usize::try_from(port) else { return };
    if ASKER.spawn(ask, port_arg).is_err() {
        return note(b"[ATTACK-NOTE] stage-broker-kill: no thread to ask, nothing was tried\n");
    }
    if !claimed(before) {
        return note(
            b"[ATTACK-NOTE] stage-broker-kill: the run was never seen claimed, nothing was tried\n",
        );
    }
    marker(
        b"[ATTACK-NOTE] stage-broker-kill: killing installer pid ",
        u64::from(pid),
        b" mid-stage\n",
    );
    let rc = mk_kill(u64::from(pid), SIGKILL);
    if rc != 0 {
        return marker(
            b"[ATTACK-NOTE] stage-broker-kill: MkKill refused, errno ",
            rc.unsigned_abs(),
            b"\n",
        );
    }
    let _ = mk_idle_ms(DRAIN_MS);
    marker(
        b"[ATTACK] stage-broker-kill refused: installer pid ",
        u64::from(pid),
        b" killed mid-stage of 4096 frames, its entry left to the drain\n",
    );
}
