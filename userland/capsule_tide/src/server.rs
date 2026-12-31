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
//! The service loop: a request answered as it comes, and while sessions
//! have work, a wave between requests, so a caller polling for tokens
//! always finds the engine moving. Idle for a minute, it runs the
//! the night of the drafter (`night`).

use crate::host::TideHost;
use alloc::vec;
use nonos_libc::ipc::MK_IPC_NO_WAIT;
use nonos_libc::{ipc_recv_from, ipc_reply};
use tide_abi::MAX_FRAME_BYTES;
use tide_engine::service::Service;

const SERVICE_PORT: u64 = 4620;
/// Sessions beyond those that always ride a wave.
const WAVE_WIDTH: usize = 32;

pub fn run(sized: crate::memory::Sized) -> ! {
    crate::stats::workers(crate::workers::hire());
    // Its handles and sessions are named by this start, its pid, so those
    // of an engine.tide that ended are refused, never taken for its own.
    let start = nonos_libc::mk_getpid();
    // The gate has a host and a service of its own, dropped once it has
    // run: the heap of a class has room for its models once.
    #[cfg(feature = "gate")]
    crate::gate::run(&mut TideHost::new(sized.budget, sized.class), &mut Service::started(start));
    let mut host = TideHost::new(sized.budget, sized.class);
    let mut service = Service::started(start);
    let (mut inbox, mut outbox) = (vec![0u8; MAX_FRAME_BYTES], vec![0u8; MAX_FRAME_BYTES]);
    loop {
        // Idle, the receive waits IDLE_MS, and a night runs if nothing came.
        let wait = if service.busy() { MK_IPC_NO_WAIT } else { crate::night::IDLE_MS };
        let mut sender = 0u32;
        let got = ipc_recv_from(SERVICE_PORT, &mut inbox[..], wait, &mut sender, None);
        if let (Ok(n), true) = (usize::try_from(got), sender != 0) {
            // A message that is no frame gets no reply: there is no op to
            // answer it under, and the wait of the caller ends it. The
            // sender is the word of the kernel for who sent it: a session is
            // answered only to the process that opened it.
            if let Ok(len) = service.handle(sender, &mut host, &inbox[..n], &mut outbox) {
                let _ = ipc_reply(sender, &outbox[..len]);
            }
        }
        if service.busy() {
            if let Err(e) = service.step(&mut host, WAVE_WIDTH) {
                crate::stats::fault(e);
            }
        } else if got < 0 && wait == crate::night::IDLE_MS {
            crate::night::tonight(&mut host, &mut service);
        }
    }
}
