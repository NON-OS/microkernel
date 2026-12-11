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

//! The receive loop: every frame answered by the wire server, the reply
//! sent to the pid the kernel says sent it, the silence of the project watched on
//! every wake, the scanout asked after on every wake and the compositor
//! told once if a GPU driver took it (LEAVING: drive another); and the
//! fence FLUSH ends with.

use nonos_gfx_pool::Pool;
use nonos_gfx_serve::Server;
use nonos_gfx_wire::notice::{notice, LEAVING};
use nonos_libc::{ipc_recv_from, ipc_reply, ipc_send_to_pid, mk_uptime_ms, recv_ready};

use crate::display::BootFb;

const SERVICE_INBOX: u64 = 0;
/// Wake at least this often, so the silence of an owner is seen (`Server::watch`).
const WATCH_MS: u64 = 500;

pub fn run(server: &mut Server<BootFb, Pool>) -> ! {
    // Requests are at most 256 bytes; replies the header, status and 252.
    let (mut rx, mut tx) = ([0u8; 256], [0u8; 280]);
    loop {
        let mut sender = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], WATCH_MS, &mut sender, None);
        // Asked on every wake and before every frame (`loss`).
        if server.display.tell_due() {
            let n = notice(LEAVING);
            let _ = server.owner.map(|pid| ipc_send_to_pid(pid, n.as_ref()));
        }
        let now = mk_uptime_ms().max(0) as u64;
        server.watch_said(now, |l| _ = nonos_libc::slice::bytes::debug_line(l.as_ref()));
        if !recv_ready(n) || sender == 0 {
            continue;
        }
        let len = server.handle(sender, &rx[..n as usize], &mut tx);
        server.heard(sender, now);
        if len > 0 {
            let _ = ipc_reply(sender, &tx[..len]);
        }
    }
}

/// Orders the write-combined stores before FLUSH answers.
pub fn fence() {
    // SAFETY: sfence has no operands and only orders stores.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_sfence()
    };
    #[cfg(not(target_arch = "x86_64"))]
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}
