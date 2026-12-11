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

//! Ask the network stack for what this machine has sent since boot, each
//! time the Privacy page opens: every page of its sent ledger.

use core::ptr;

use nonos_libc::{mk_ipc_call_timeout, mk_service_lookup};
use nonos_sent_ledger::ledger::CAP;
use nonos_sent_ledger::wire::{HEAD, PAGE, RECORD};

use super::sent::{request, take, Asked, Sent, HDR_LEN};

/// net.core answers the IP family under this name on the desktop.
const SERVICE: &[u8] = b"net.ip";
const CALL_TIMEOUT_MS: u64 = 500;

pub fn probe_sent() -> Sent {
    let mut sent = Sent::new();
    let mut port: u32 = 0;
    let rc =
        mk_service_lookup(SERVICE.as_ptr(), SERVICE.len(), &mut port as *mut u32, ptr::null_mut());
    if rc != 0 || port == 0 {
        sent.asked = Asked::NoService;
        return sent;
    }
    let mut resp = [0u8; HDR_LEN + HEAD + PAGE * RECORD];
    // One page more than the ledger can hold bounds the asking.
    for _ in 0..=CAP / PAGE {
        let req = request(sent.count as u32);
        let got = mk_ipc_call_timeout(
            port as u64,
            req.as_ptr(),
            req.len(),
            resp.as_mut_ptr(),
            resp.len(),
            CALL_TIMEOUT_MS,
        );
        let reply = if got > 0 { &resp[..(got as usize).min(resp.len())] } else { &[][..] };
        if take(&mut sent, reply) != Some(true) {
            break;
        }
    }
    sent
}
