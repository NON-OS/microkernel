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

//! ADR 0004, condition 2, as the first release can show it: this capsule
//! brings the free frames to just under `FRAME_RESERVE` and one run of
//! `stage_pad` with anonymous memory of its own, then three groups (two
//! children and itself, each its own account) ask the installer for a load
//! at once. No claim is admitted unless `FRAME_RESERVE` stays free beyond
//! every promise, so all three are ENOMEM. The row brings free to the
//! reserve and two runs less a frame and admits at most one; that needs
//! three stages in flight together, and the installer stages one at a
//! time, freeing each run before the next. `low_water` is in the idle line
//! of the kernel, which the boot lane reads against `FRAME_RESERVE`. An
//! ENOMEM here does not say which bound refused it; the kernel prints
//! `[STAGE] promise refused` for the reserve alone, with the parent of the
//! load, and the lane asks one for each of the three pids the begin note
//! names, between the notes around the loads, before this check passes
//! (nonos-ci/attack_suite/stage_lines.py).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use crate::parent::SELF;
use crate::stage_mem as mem;
use crate::stage_wire::{installer, load, my_tid, Answer, ENOMEM, FRAME_RESERVE, PAD, PAD_FRAMES};

/// Below the claim by this many frames, so what other processes free
/// meanwhile cannot lift it over.
const MARGIN: u64 = 512;
const TARGET: u64 = FRAME_RESERVE + PAD_FRAMES - 1 - MARGIN;
const CHUNK: usize = 256 * 1024;
/// Chunks at most: 64 GiB of them, so the fill always ends.
const CHUNKS_MAX: usize = 262_144;
const LOAD_MS: u64 = 30_000;

fn start_go() -> Result<Child, String> {
    let mut child = Command::new(SELF);
    child.arg("stage-go").stdin(Stdio::piped()).stdout(Stdio::piped());
    child.spawn().map_err(|e| format!("no child group: {e}"))
}

/// Memory of this capsule, written, until the free frames are at TARGET.
fn fill() -> Result<Vec<Vec<u8>>, String> {
    let mut held = Vec::new();
    for _ in 0..CHUNKS_MAX {
        let free = mem::now().ok_or("MkProcStat gave no header")?.free_frames;
        if free <= TARGET {
            return Ok(held);
        }
        let bytes = usize::try_from((free - TARGET).saturating_mul(4096)).unwrap_or(CHUNK);
        held.push(vec![1u8; bytes.min(CHUNK)]);
    }
    Err("the free frames never came down to the target".into())
}

fn answer_of(child: &mut Child) -> String {
    let mut line = String::new();
    if let Some(out) = child.stdout.take() {
        let _ = BufReader::new(out).read_line(&mut line);
    }
    let _ = child.wait();
    line.trim().to_string()
}

pub fn check() -> Result<String, String> {
    let port = installer().ok_or("no installer")?;
    // The installer reads a load into its heap: grown once here, not under the fill.
    if let Answer::Call(e) = load(port, PAD, LOAD_MS) {
        return Err(format!("the installer call was refused {e}: its peer list lacks installer"));
    }
    let mut children = [start_go()?, start_go()?];
    let held = fill()?;
    // The installer names the sender of each load as its parent: this thread and each child.
    let [a, b] = children.each_ref().map(Child::id);
    println!("[ATTACK-NOTE] stage-reserve: loads begin pids={},{a},{b}", my_tid());
    for c in &mut children {
        let sent = c.stdin.as_mut().map(|i| i.write_all(b"go\n"));
        sent.ok_or("no stdin")?.map_err(|e| format!("go: {e}"))?;
    }
    let own = load(port, PAD, LOAD_MS);
    let theirs = children.each_mut().map(answer_of);
    println!("[ATTACK-NOTE] stage-reserve: loads end");
    let at = mem::now().map_or(0, |m| m.free_frames);
    drop(held);
    let want = format!("STAGE refused {ENOMEM}");
    let refused =
        theirs.iter().filter(|a| **a == want).count() + usize::from(own == Answer::Refused(ENOMEM));
    let detail = format!(
        "free {at} frames at the end of the loads; this group {own:?}, the two children {theirs:?}"
    );
    if refused == 3 {
        Ok(format!("all three ENOMEM under the reserve; {detail}"))
    } else {
        Err(detail)
    }
}
