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

//! What the ops share: the lab, the clock, the band, the bits of a caller.

use alloc::vec;
use nonos_libc::{slice::bytes::args_into, mk_cap_check, slice::bytes::debug_line, mk_ipc_call, slice::service::service_lookup_into, mk_time_millis};
use nonos_raw_packet::admit::Refusal;
use nonos_raw_wire::*;

use super::KIND_RAW_NET;
use crate::indicator::{notice, shown};
use crate::lab::{self, Config};

/// The lab this net.raw was spawned to serve, from its arguments.
pub(super) fn spawned_lab() -> Option<Config> {
    let mut raw = vec![0u8; 256];
    let n = usize::try_from(args_into(&mut raw[..])).ok()?;
    lab::from_args(raw.get(..n)?)
}

pub(super) fn now() -> u64 {
    u64::try_from(mk_time_millis()).unwrap_or(0)
}

/// Show or take down the raw network mark of the band; whether the compositor
/// answered that it is shown.
pub(super) fn band(on: bool) -> bool {
    let name = b"compositor";
    let (mut port, mut pid) = (0u32, 0u32);
    let found = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid)) >= 0 && port != 0;
    let req = notice(KIND_RAW_NET, on);
    let mut resp = [0u8; 32];
    let rc = if found {
        mk_ipc_call(u64::from(port), req.as_ptr(), req.len(), resp.as_mut_ptr(), resp.len())
    } else {
        -1
    };
    shown(rc, &resp)
}

/// Whether `sender` holds every bit of `mask`, asked of the kernel. A
/// refusal is logged as the kernel logs its own, `[CAP-DENY] pid=N`, so the
/// attack suite pairs it with the attempt that caused it.
pub(super) fn holds(sender: u32, mask: u64, op: &str) -> bool {
    if mk_cap_check(sender, mask) {
        return true;
    }
    let line = alloc::format!("[CAP-DENY] pid={sender} net.raw: {op} needs caps={mask:#x}\n");
    let _ = debug_line(line.as_bytes());
    false
}

pub(super) fn reason(r: Refusal) -> u8 {
    match r {
        Refusal::Malformed(_) => REASON_MALFORMED,
        Refusal::Shape => REASON_SHAPE,
        Refusal::Source => REASON_SOURCE,
        Refusal::Destination => REASON_DESTINATION,
        Refusal::Protocol => REASON_PROTOCOL,
    }
}
