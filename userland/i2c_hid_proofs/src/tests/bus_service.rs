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

//! The shipping controller handlers behind the HID driver's calls, routed
//! as the controller routes them (server/route.rs) and answered as the
//! process the test names, so several HID driver processes and several
//! controllers can share one bench.

use std::cell::Cell;

use i2c_transfer_proofs::driver::Driver;
use i2c_transfer_proofs::protocol::{
    parse, response, E_BAD_OP, E_INVAL, IPC_PAYLOAD_MAX, OP_ACPI_HID, OP_GPIO_DOORBELL, OP_PROBE,
    OP_REFUSE_HID, OP_TRANSFER,
};
use i2c_transfer_proofs::server::handlers::{acpi_hid, doorbell, probe, refuse_hid, transfer};
use i2c_transfer_proofs::server::route::bus_for;
use nonos_libc::{serve, take_reply, Served};

thread_local! {
    /// The HID driver process the next call to the controller comes from.
    static CLIENT: Cell<u32> = const { Cell::new(0) };
}

/// Run `f` as the HID driver process `pid`.
pub fn as_client<R>(pid: u32, f: impl FnOnce() -> R) -> R {
    CLIENT.with(|c| c.set(pid));
    f()
}

fn service(buses: &[Driver], req: &[u8], resp: &mut [u8]) -> i64 {
    let Some((request, body)) = parse(req) else { return E_INVAL as i64 };
    let pid = CLIENT.with(Cell::get);
    let Some(c) = bus_for(buses, pid) else { return E_INVAL as i64 };
    let mut out = [0u8; IPC_PAYLOAD_MAX];
    match request.op {
        OP_TRANSFER => transfer::handle(c, pid, &request, body, &mut out),
        OP_PROBE => probe::handle(c, pid, &request, body, &mut out),
        OP_ACPI_HID => acpi_hid::handle(c, pid, &request, &mut out),
        OP_REFUSE_HID => refuse_hid::handle(c, pid, &request, body, &mut out),
        OP_GPIO_DOORBELL => doorbell::handle(c, pid, &request, &mut out),
        _ => {
            let n = response(request.op, request.request_id, E_BAD_OP, &[], &mut out);
            resp[..n].copy_from_slice(&out[..n]);
            return n as i64;
        }
    }
    let reply = take_reply().expect("the handler replied");
    assert_eq!(reply.0, pid, "a reply went to another process");
    resp[..reply.1.len()].copy_from_slice(&reply.1);
    reply.1.len() as i64
}

/// The controllers `buses` served behind the HID driver's calls.
pub fn served(buses: Vec<Driver>) -> Served {
    serve(move |req, resp| service(&buses, req, resp))
}
