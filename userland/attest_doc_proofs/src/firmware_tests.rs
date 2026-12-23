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

//! The firmware entry the kernel files under pid 0: About lists it, counts
//! it, and lets it admit nothing, as firmware and never as a running program.

use crate::proofs::census::marks::CAP_NETWORK;
use crate::proofs::census::{census, Admitted, Proc};
use crate::proofs::firmware::{is_firmware, FIRMWARE_LABEL, FIRMWARE_PID};

const RUNNING: u8 = 2;

fn a(pid: u32, caps: u64) -> Admitted {
    Admitted { pid, caps, authority: 0 }
}

#[test]
fn only_pid_zero_is_the_firmware() {
    assert_eq!((FIRMWARE_PID, FIRMWARE_LABEL), (0, &b"firmware tables"[..]));
    assert!(is_firmware(0));
    assert!([1, 2, 255, u32::MAX].iter().all(|&p| !is_firmware(p)));
}

#[test]
fn the_firmware_entry_admits_no_process() {
    // Should the table ever show a pid 0 row, the measurement of the tables
    // must not vouch for it.
    let procs = [
        Proc { pid: 0, state: RUNNING, uptime_ms: 60_000, caps: 0x19, name: b"idle" },
        Proc { pid: 2, state: RUNNING, uptime_ms: 60_000, caps: 0x19, name: b"vfs" },
    ];
    let c = census(&procs, &[a(0, CAP_NETWORK), a(2, 0x19)]);
    assert_eq!((c.running, c.admitted, c.network), (2, 1, 0));
    assert_eq!((c.unadmitted, c.first_unadmitted), (1, Some(0)));
}

#[test]
fn the_firmware_entry_alone_counts_as_no_running_capsule() {
    let procs = [Proc { pid: 2, state: RUNNING, uptime_ms: 60_000, caps: 0x19, name: b"vfs" }];
    let c = census(&procs, &[a(0, 0), a(2, 0x19)]);
    assert_eq!((c.running, c.admitted, c.unadmitted), (1, 1, 0));
}
