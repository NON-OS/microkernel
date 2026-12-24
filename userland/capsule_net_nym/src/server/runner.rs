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

//! `run`: wait up to 400 ms for a request; idle turns run directory, connect,
//! keepalive, pump, resend and send ticks, and busy turns still run the clocks.

use alloc::vec;
use nonos_libc::ipc_recv_from;

use crate::protocol::IPC_PAYLOAD_MAX;

use super::parse_req::HDR_LEN;

const SERVICE_INBOX: u64 = 0;
/// How long to wait for a request before spending the gap on the mixnet.
/// Long enough that an idle capsule is not spinning, short enough that a
/// client arriving early is not left behind a gateway it never asked about.
const IDLE_MS: u64 = 400;

pub fn run() -> ! {
    let mut rx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut tx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut reporter = super::report::Reporter::default();
    loop {
        let mut sender = 0u32;
        // Woken for the next tick of the sender as well as for a request.
        // Longer while there is no lease to dial over (offline_wait.rs).
        let offline = super::connect_tick::offline();
        let wait = super::offline_wait::wait(offline, super::outbound::wait_ms(IDLE_MS));
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait, &mut sender, None);
        // Before the directory tick, which waits for the sessions to empty.
        super::reap::reap_if_due();
        if n <= 0 || sender == 0 {
            // Nothing to serve, so spend the gap on the work that has to
            // happen before anything can be served.
            //
            // The directory comes first. It is fetched over net.tcp and needs
            // no gateway, and holding a session across a fetch is what loses
            // one: a fetch takes seconds, the keepalive falls due while it
            // runs, and the ping afterwards finds a gateway that has closed
            // an idle connection. Fetching before there is a session to lose
            // avoids that, and the first gateway dialled is then one the
            // directory describes, which is the only kind a route home can
            // end at.
            super::directory_tick::directory_tick();
            super::connect_tick::connect_tick();
            super::keepalive::keepalive_tick();
            // Last, because the two above are what create a link to read.
            super::pump_tick::pump_tick();
            // After the read, so an acknowledgement that has just come in
            // takes its fragment off before the fragment is sent again.
            super::resend_tick::resend_tick();
            // Last: whatever the ticks above queued leaves on the clock.
            super::outbound::tick();
            super::report::report_due(&mut reporter);
            continue;
        }
        super::serve_one::serve_one(sender, &mut rx[..n as usize], &mut tx);
        // A client polling before the first directory fetch kept the loop
        // busy, and the fetch and the dial waited for an idle turn that never
        // came: every client was refused. They get a turn here too, at most
        // once a second (busy_ticks.rs, NKA-2026-071).
        super::busy_ticks::busy_ticks();
        // A reader polling for a slow reply keeps this loop from ever going
        // idle, and the ping above only ran when it did: the link went
        // unpinged for exactly as long as someone was waiting on it. The
        // ping keeps its own clock, so this costs a comparison when not due.
        super::keepalive::keepalive_tick();
        // The same holds for a fragment waiting on its acknowledgement: a
        // busy loop must not be the reason it is never sent again.
        super::resend_tick::resend_tick();
        // A busy loop must not hold the clock back either: a tick that waits
        // on the request of a client would mark the moment the client was active.
        super::outbound::tick();
        super::report::report_due(&mut reporter);
    }
}
