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
//! Whether the anonymity networks are up, for the panel: The gateway of Nym and
//! how far Tor has bootstrapped, asked of net.nym and net.anon as `nym`
//! asks, each with a short wait so a busy capsule reads as busy instead of
//! holding the street still.

use alloc::{format, string::String};
use nonos_libc::{mk_ipc_call_timeout, slice::service::service_lookup_into};

/// The name of a capsule, its protocol magic and status op; the header
/// length; how long a status may take, in ms, before it is called busy.
type Ask = (&'static [u8], u32, u16);
pub(crate) const NYM: Ask = (b"net.nym", 0x4E59_4D31, 1);
const TOR: Ask = (b"net.anon", 0x414E_4F31, 2);
const HDR: usize = 20;
const WAIT_MS: u64 = 40;

/// The reply body to `op` of `(service, magic, op)`, or why there is none.
pub(crate) fn ask((service, magic, op): Ask) -> Result<[u8; 16], &'static str> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(service.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return Err("not running");
    }
    let mut tx = [0u8; HDR];
    tx[0..4].copy_from_slice(&magic.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    let mut rx = [0u8; HDR + 16];
    let n = mk_ipc_call_timeout(port as u64, tx.as_ptr(), HDR, rx.as_mut_ptr(), rx.len(), WAIT_MS);
    if n < HDR as i64 {
        return Err("busy, did not answer");
    }
    if rx[8..10] != [0, 0] {
        return Err("refused the question");
    }
    rx[HDR..].try_into().map_err(|_| "answered short")
}

/// The line of the mixnet: the gateway it holds, or that it has none yet.
pub fn nym() -> String {
    let state = match ask(NYM) {
        Ok(b) if b[..4] == [0, 0, 0, 0] => String::from("up, no gateway yet"),
        Ok(b) => format!("gateway {}.{}.{}.{}", b[0], b[1], b[2], b[3]),
        Err(why) => String::from(why),
    };
    format!("mixnet    {state}")
}

/// The line of the Tor network: its bootstrap stage and open circuits.
pub fn tor() -> String {
    let state = match ask(TOR) {
        Ok(b) => {
            let stage = ["cold", "anchored", "joining", "ready"].get(b[0] as usize).copied();
            let open = u32::from_le_bytes([b[9], b[10], b[11], b[12]]);
            format!("{}, {open} circuits open", stage.unwrap_or("unknown"))
        }
        Err(why) => String::from(why),
    };
    format!("tor       {state}")
}
