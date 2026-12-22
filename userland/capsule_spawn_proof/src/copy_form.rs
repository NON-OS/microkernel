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

//! The copy form of MkProcSpawn (gate A1.1), from a child started without
//! LocalSign: std starts a program with no certificate as the program of
//! this process, so a copy of the own image byte for byte runs, and the
//! same copy with one byte flipped is refused EACCES. Each line names the
//! case it is about (copy_verdict.rs).

use std::process::Command;

const IMAGE: &str = "/capsules/spawn_proof.elf";
const DIR: &str = "/tmp/spawn_proof/copy";

/// The child half: one line, and 0 when both held.
pub fn run() -> i32 {
    match check() {
        Ok(line) => {
            println!("{line}");
            0
        }
        Err(why) => {
            println!("{why}");
            1
        }
    }
}

fn check() -> Result<String, String> {
    let mut image = std::fs::read(IMAGE).map_err(|e| format!("read {IMAGE}: {e}"))?;
    std::fs::create_dir_all(DIR).map_err(|e| format!("mkdir {DIR}: {e}"))?;
    let (same, flipped) = (format!("{DIR}/same"), format!("{DIR}/flipped"));
    std::fs::write(&same, &image).map_err(|e| format!("write {same}: {e}"))?;
    let at = image.len() / 2;
    image[at] ^= 0x01;
    std::fs::write(&flipped, &image).map_err(|e| format!("write {flipped}: {e}"))?;
    crate::copy_verdict::exact(Command::new(&same).arg("copied").status())?;
    crate::copy_verdict::flipped(at, Command::new(&flipped).arg("copied").status())
}
