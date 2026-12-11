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

//! The figures in the order docs/platform/records.md gives them, then the
//! line tools/nonos-records reads up to.

use nonos_libc::mk_idle_ms;
use nonos_libc::slice::service::service_lookup_into;

use crate::io::{self, Clock};
use crate::stats::DONE;

/// Why the Linux start is not taken. MkToolRun starts tool.linux for a
/// caller only within the rights of the caller, or for a launcher
/// (SpawnWindow); capsule_linux holds ForeignExec, StoreWrite and the
/// graphics rights, none of which the calls of a probe need.
const LINUX_WHY: &str = "a capsule starts tool.linux only holding every right capsule_linux \
holds (ForeignExec, StoreWrite, graphics) or SpawnWindow, and the probe holds neither";

pub fn run() -> i32 {
    let Some(clock) = Clock::new() else {
        io::say("[RECORD] clock absent: the clock page gives no counter rate");
        io::say(DONE);
        return 1;
    };
    match sockets() {
        Some(svc) => {
            crate::loopback::run(svc, clock);
            crate::virtio::run(svc, clock);
        }
        None => {
            for name in ["loopback_tcp_throughput", "loopback_tcp_rtt", "virtio_net_tcp_throughput"]
            {
                io::skipped(name, "net.sockets did not register within 60 s");
            }
        }
    }
    crate::disk::run(clock);
    io::skipped("linux_start_true", LINUX_WHY);
    io::say(DONE);
    0
}

/// net.sockets' port. Init starts the probe right after the network stack,
/// so the service may not have registered yet.
fn sockets() -> Option<u32> {
    for _ in 0..600 {
        let (mut port, mut pid) = (0u32, 0u32);
        let rc = service_lookup_into(b"net.sockets".as_ref(), Some(&mut port), Some(&mut pid));
        if rc >= 0 && pid != 0 && port != 0 {
            return Some(port);
        }
        let _ = mk_idle_ms(100);
    }
    None
}
