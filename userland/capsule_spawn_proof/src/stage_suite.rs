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

//! The ADR 0004 stage checks, one PASS, FAIL or SKIP line each. They run
//! only where the store carries `stage_pad`, the lane that boots a kernel
//! built with `nonos-staged-load`; anywhere else one SKIP line says so.
//! Every staged load goes through the installer, so this capsule must
//! reach it: a call the kernel refuses fails every check at once rather
//! than letting each pass on loads that never happened.

use crate::stage_mem as mem;
use crate::stage_wire::{installer, load, Answer, PAD, PAD_IMAGE};
use crate::{stage_kill, stage_kill_points, stage_parent_death, stage_reserve};

const CHECKS: [&str; 4] =
    ["stage reserve", "stage kill", "stage parent death", "stage kill points"];
const PROBE_MS: u64 = 30_000;

fn report(name: &str, r: Result<String, String>) {
    match r {
        Ok(detail) => println!("NONOS spawn proof PASS {name}: {detail}"),
        Err(detail) => println!("NONOS spawn proof FAIL {name}: {detail}"),
    }
}

/// Why no check can run, or None when the installer loads `stage_pad`.
fn blocked() -> Option<String> {
    let Some(port) = installer() else { return Some("no installer in this image".into()) };
    match load(port, PAD, PROBE_MS) {
        Answer::Child(_) => None,
        Answer::Call(e) => Some(format!(
            "the call to the installer was refused {e}: the signed IPC peer list of this \
             capsule must name installer"
        )),
        Answer::Refused(e) => Some(format!("the installer would not load stage_pad: {e}")),
    }
}

pub fn run() {
    if std::fs::metadata(format!("{PAD_IMAGE}.elf")).is_err() {
        println!("NONOS spawn proof SKIP stage checks: no {PAD_IMAGE}.elf, not the stage lane");
        return;
    }
    if let Some(why) = blocked() {
        CHECKS.iter().for_each(|name| report(name, Err(why.clone())));
        return;
    }
    report(CHECKS[0], stage_reserve::check());
    // After the loads above, so the heap the installer grew is in it.
    let Some(before) = mem::now() else {
        return CHECKS[1..].iter().for_each(|n| report(n, Err("MkProcStat gave no header".into())));
    };
    report(CHECKS[1], stage_kill::check(before));
    report(CHECKS[2], stage_parent_death::check(before));
    report(CHECKS[3], stage_kill_points::check());
}
