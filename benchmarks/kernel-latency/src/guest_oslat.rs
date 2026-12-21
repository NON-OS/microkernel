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

//! The probes of the kernel latency rows, run by the guest init after the
//! cases of this program: ../os-latency/linux_lat.c, built and carried
//! into the initramfs as /oslat by run.py, with the samples and CPUs the
//! os-latency method sets (oslat.py holds the same list). Absent on a host
//! run or a guest built without it, and then nothing is printed.

use std::io::Write;
use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "/oslat";

/// Probe and samples per run; equal to PROBES in oslat.py.
pub const PROBES: [(&str, u32); 3] =
    [("syscall", 1_000_000), ("pipe", 100_000), ("switch", 100_000)];

pub fn run() {
    if !Path::new(PROGRAM).exists() {
        return;
    }
    for (probe, n) in PROBES {
        // Its line must follow the lines already printed, not overtake them.
        let _ = std::io::stdout().flush();
        let status = Command::new(PROGRAM).args([probe, &n.to_string(), "2", "3"]).status();
        if !matches!(status, Ok(s) if s.success()) {
            println!("LINUX oslat {probe}: FAIL {status:?}");
        }
    }
}
