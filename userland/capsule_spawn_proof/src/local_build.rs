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

//! A program this machine built, run as cargo runs a build script: a copy of
//! this capsule's own image with no certificate beside it, started by std's
//! Command, which vouches for it with MkLocalSign and spawns it in
//! MkProcSpawn's local form. The image is the vendor's own, so this is also
//! the attack where a signed image is re-run as a local build: it gets the
//! local tier and nothing its signature would give.
//!
//! The child checks from the inside that it reaches its file root and
//! nothing else; the parent checks the refusals the kernel owes a request.

use std::process::Command;

use crate::raw::call4;

#[path = "local_build/child.rs"]
mod child;
#[path = "local_build/refuse.rs"]
mod refuse;
#[path = "local_build/request.rs"]
mod request;
#[path = "local_build/tool_sign.rs"]
mod tool_sign;

pub use child::child;
pub use tool_sign::sign_child;

const WS: &str = "/tmp/spawn_proof/ws";
const ROOT: &str = "/tmp/spawn_proof/ws/crate";
const PROGRAM: &str = "/tmp/spawn_proof/ws/crate/build-script";
const IMAGE: &str = "/capsules/spawn_proof.elf";

const fn tag4(b: &[u8; 4]) -> u64 {
    (b[0] as u64) | ((b[1] as u64) << 8) | ((b[2] as u64) << 16) | ((b[3] as u64) << 24)
}

const MLCG: u64 = tag4(b"MLCG");
const MLSG: u64 = tag4(b"MLSG");
const MFRT: u64 = tag4(b"MFRT");
const MGPD: u64 = tag4(b"MGPD");
const MTRN: u64 = tag4(b"MTRN");
const MDRD: u64 = tag4(b"MDRD");
const MSVL: u64 = tag4(b"MSVL");
const ENOENT: i64 = -2;

/// MkLocalConsent's ops.
const GRANT: u64 = 0;
const REVOKE: u64 = 1;

/// CoreExec | IPC | Memory | FileSystem: the local ceiling, all of which
/// this capsule holds.
const CEILING: u64 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 6);
const NETWORK: u64 = 1 << 2;

fn setup() -> Result<Vec<u8>, String> {
    let rc = call4(MLCG, GRANT, [0u8; 32].as_mut_ptr() as u64, 0, 0);
    if rc < 0 {
        return Err(format!("MkLocalConsent grant returned {rc}"));
    }
    for dir in [ROOT, &format!("{WS}/crate2"), &format!("{ROOT}/src")] {
        std::fs::create_dir_all(dir).map_err(|e| format!("mkdir {dir}: {e}"))?;
    }
    std::fs::write(format!("{ROOT}/src/in.txt"), b"inside").map_err(|e| format!("write: {e}"))?;
    std::fs::write(format!("{WS}/secret.txt"), b"outside").map_err(|e| format!("write: {e}"))?;
    std::fs::write(format!("{WS}/crate2/x.txt"), b"sibling").map_err(|e| format!("write: {e}"))?;
    let elf = std::fs::read(IMAGE).map_err(|e| format!("read {IMAGE}: {e}"))?;
    std::fs::write(PROGRAM, &elf).map_err(|e| format!("write {PROGRAM}: {e}"))?;
    Ok(elf)
}

/// The child through std's Command: every inside check it reports must pass.
pub fn through_command() -> Result<String, String> {
    let out = Command::new(PROGRAM)
        .arg("local")
        .current_dir(ROOT)
        .output()
        .map_err(|e| format!("Command refused the local build: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let bad: Vec<&str> = text.lines().filter(|l| !l.starts_with("LOCAL ok ")).collect();
    let good = text.lines().filter(|l| l.starts_with("LOCAL ok ")).count();
    if !out.status.success() || !bad.is_empty() || good < CHILD_CHECKS {
        return Err(format!("{:?}, {good} ok, {}", out.status, bad.join(" | ")));
    }
    Ok(format!("{good} checks inside the child, all held"))
}

/// How many checks the child makes.
const CHILD_CHECKS: usize = 11;

pub fn run(report: impl Fn(&str, Result<String, String>)) {
    let elf = match setup() {
        Ok(elf) => elf,
        Err(e) => return report("local build", Err(e)),
    };
    report("local build through Command", through_command());
    report("local build refusals", refuse::refusals(&elf));
    report("no tool and no trailer", tool_sign::refusals());
}
