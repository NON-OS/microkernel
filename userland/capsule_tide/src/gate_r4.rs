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
//! R4: the 70B planner for many agents on a 16 GB machine. Where the disk
//! carries r1-llama-70b, it is opened as the class of the machine keeps it
//! (streamed through the tide on the 16 GB class) and its 32 agents ride
//! the waves together (`gate_run`: the `[TIDE-GATE] class 16g-r4` line
//! with their tokens per second together, and every record re-run), then
//! one session alone is timed (`[TIDE-SPEED] class 16g-r4`). Where it does
//! not, the pass says so. "[TIDE-R4] done" ends it either way.

use crate::gate_call::{call, open_tier};
use crate::gate_run::sessions;
use crate::gate_speed::speed;
use crate::gate_timed::Timed;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use tide_abi::{errno, Handle, Op};
use tide_engine::service::Service;

const TIER: &str = "r1-llama-70b";
const LABEL: &str = "class 16g-r4 r1-llama-70b";
/// The agents R4 counts on a 16 GB machine.
const AGENTS: usize = 32;

pub fn run(host: &mut TideHost, s: &mut Service) {
    // Read directly, the open reads and checks the whole file before its
    // first token: tens of minutes for the planner on a slow drive.
    if let Some(e) = tide_engine::catalogue::MODELS.iter().find(|e| e.tier == TIER) {
        note(
            format!(
                "[TIDE-R4] {TIER}: opening, its {} bytes read and checked whole first\n",
                e.bytes
            )
            .as_bytes(),
        );
    }
    match open_tier(host, s, TIER) {
        Err(("open", e)) if e == errno::ENOENT => {
            note(format!("[TIDE-R4] {TIER} is not on this disk\n").as_bytes());
        }
        Err((step, e)) => {
            note(format!("[TIDE-R4] {TIER}: failed at {step}: errno {e}\n").as_bytes())
        }
        Ok((_, info)) => {
            if let Err((step, e)) = sessions(host, s, LABEL, &info, AGENTS) {
                note(format!("[TIDE-GATE] {LABEL}: failed at {step}: errno {e}\n").as_bytes());
            }
            match speed(host, s, LABEL, &info) {
                Ok(t) => note(read_line(&t).as_bytes()),
                Err((step, e)) => {
                    note(format!("[TIDE-SPEED] {LABEL}: failed at {step}: errno {e}\n").as_bytes())
                }
            }
            if let Err(e) = call(s, host, Op::CloseModel, &Handle { id: info.handle as u64 }, &[]) {
                note(format!("[TIDE-R4] {TIER}: failed at close: errno {e}\n").as_bytes());
            }
        }
    }
    note(b"[TIDE-R4] done\n");
}

/// What the single session read from the drive over its whole time,
/// prompt and decode, and the rate: the figure set against the drive
/// rated sequential read.
fn read_line(t: &Timed) -> String {
    let ms = t.first_ms + t.decode_ms;
    let mb_s = (t.streamed / 1000).checked_div(ms).unwrap_or(0);
    format!(
        "[TIDE-R4] {TIER}: read {} MiB in {ms} ms over {} waves, {mb_s} MB/s\n",
        t.streamed >> 20,
        t.waves
    )
}
