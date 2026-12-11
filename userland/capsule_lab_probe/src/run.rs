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

//! The run of the probe: the lab from its arguments, one raw socket, a SYN to
//! each of a few ports on the host of the lab (send.rs), then what came back
//! (listen.rs).

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::slice::bytes::args_into;
use nonos_raw_packet::cidr::Cidr;
use nonos_raw_wire::*;

use crate::io::{report, say};
use crate::lab;
use crate::listen::listen;
use crate::raw::Raw;
use crate::send::send_syns;

fn spawned_lab() -> Option<lab::Config> {
    let mut raw = vec![0u8; 256];
    let n = usize::try_from(args_into(&mut raw[..])).ok()?;
    lab::from_args(raw.get(..n)?)
}

/// The host of the lab: the address of its first network plus 2.
fn host_of(net: Cidr) -> [u8; 4] {
    u32::from_be_bytes(net.addr).wrapping_add(2).to_be_bytes()
}

pub(crate) fn run() -> i32 {
    let Some(lab) = spawned_lab() else {
        say("no lab in my arguments");
        return 1;
    };
    let nets: Vec<Cidr> = lab.nets().collect();
    let host = host_of(nets[0]);
    let Some(mut raw) = Raw::find() else {
        say("net.raw never came up");
        return 1;
    };
    let (status, body) = raw.call(OP_OPEN, &(WANT_INJECT | WANT_CAPTURE).to_le_bytes());
    let Some(handle) = (status == E_OK).then(|| u32_at(&body, 0)).flatten() else {
        say(&format!("open refused, status {status}"));
        return 1;
    };
    let h = handle.to_le_bytes();
    send_syns(&mut raw, &h, lab.addr, host);
    let heard = listen(&mut raw, &h, lab.addr, host, &nets);
    let _ = raw.call(OP_CLOSE, &h);
    report(host, heard);
    0
}
