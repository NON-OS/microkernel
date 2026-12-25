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

//! Receive, serve, reply; look for the stick twice a second between.

use alloc::vec;

use nonos_drives::wire::{serve, HEADER};
use nonos_drives::Watch;
use nonos_libc::{ipc_recv_from, ipc_reply, mk_uptime_ms};

use crate::kernel_stick::{writes_granted, KernelStick};

const SERVICE_PORT: u64 = 4456;
/// The longest a receive waits, so the watch is never later than this past
/// its time.
const WAIT_MS: u64 = 100;

pub fn run() -> ! {
    let mut stick = KernelStick;
    let mut watch = Watch::new(writes_granted());
    let mut msg = vec![0u8; HEADER + 64];
    loop {
        let now = u64::try_from(mk_uptime_ms()).unwrap_or(0);
        watch.tick(now, &mut stick);
        let mut sender = 0u32;
        let got = ipc_recv_from(SERVICE_PORT, &mut msg, WAIT_MS, &mut sender, None);
        if got > 0 && sender != 0 {
            let reply = serve(&mut watch, &mut stick, &msg[..got as usize]);
            let _ = ipc_reply(sender, &reply);
        }
    }
}
