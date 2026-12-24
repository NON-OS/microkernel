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

//! Exercise datagram binding through the service handlers on a machine without a link.

extern crate alloc;

pub use net_core_proofs::protocol;
#[path = "offline/services.rs"]
mod services;
pub use services::{device, handles, iface, listeners, server, watch};

#[path = "../../capsule_net_core/src/server/handlers/udp/bind.rs"]
mod bind;
#[path = "../../capsule_net_core/src/server/handlers/udp/unbind.rs"]
mod unbind;
#[path = "../../capsule_net_core/src"]
mod core_source {
    pub mod udp_ports;
}
pub use core_source::udp_ports;
#[path = "offline/state.rs"]
pub mod state;

use protocol::udp::{E_BAD_ADDR, E_NO_SOCKET, E_OK, E_PORT_IN_USE, MAGIC_NUDP, OP_BIND, OP_UNBIND};
use server::parse_req::Request;

fn request(owner: u32, op: u16, port: u16) -> u16 {
    let req = Request { magic: MAGIC_NUDP, op, request_id: 1 };
    let mut tx = [0; 20];
    match op {
        OP_BIND => bind::handle(owner, &req, &port.to_le_bytes(), &mut tx),
        OP_UNBIND => unbind::handle(owner, &req, &port.to_le_bytes(), &mut tx),
        _ => panic!("unexpected operation"),
    }
    u16::from_le_bytes([tx[8], tx[9]])
}

#[test]
fn offline_datagram_port_binds_exclusively_and_reopens_after_close() {
    let _guard = nonos_libc::serial();
    *state::globals::NET.lock() = None;
    assert!(state::with_iface(|_, _, _| ()).is_none());
    assert_eq!(request(1, OP_BIND, 0), E_BAD_ADDR);
    assert_eq!(request(1, OP_BIND, 49152), E_OK);
    assert_eq!(request(2, OP_BIND, 49152), E_PORT_IN_USE);
    assert_eq!(request(2, OP_UNBIND, 49152), E_NO_SOCKET);
    assert_eq!(request(1, OP_UNBIND, 49152), E_OK);
    assert_eq!(request(2, OP_BIND, 49152), E_OK);
    assert!(state::with_iface(|_, _, _| ()).is_none());
    assert_eq!(request(2, OP_UNBIND, 49152), E_OK);
}

#[test]
fn first_link_preserves_a_bound_port_and_replacement_retires_it() {
    use smoltcp::iface::{Config, Interface};
    use smoltcp::phy::{Loopback, Medium};
    use smoltcp::time::Instant;
    use smoltcp::wire::HardwareAddress;

    let _guard = nonos_libc::serial();
    *state::globals::NET.lock() = None;
    let attach = |port| {
        let mut dev = Loopback::new(Medium::Ip);
        let link = Interface::new(Config::new(HardwareAddress::Ip), &mut dev, Instant::ZERO);
        state::store::store((link, device::NicDevice { port }));
    };
    assert_eq!(request(1, OP_BIND, 53000), E_OK);
    attach(7);
    assert_eq!(request(2, OP_BIND, 53000), E_PORT_IN_USE);
    assert_eq!(request(1, OP_UNBIND, 53000), E_OK);
    assert_eq!(request(2, OP_BIND, 53000), E_OK);
    attach(9);
    assert_eq!(request(2, OP_UNBIND, 53000), E_NO_SOCKET);
    assert_eq!(request(1, OP_BIND, 53000), E_OK);
    assert_eq!(request(1, OP_UNBIND, 53000), E_OK);
    *state::globals::NET.lock() = None;
}

/// A link that replaces another takes the lease of the one before with it:
/// Settings never shows a lease from a link that is gone. The first link
/// of the stack replaces none, and the lease set for it stands.
#[test]
fn a_replaced_link_leaves_no_lease_behind() {
    use smoltcp::iface::{Config, Interface};
    use smoltcp::phy::{Loopback, Medium};
    use smoltcp::time::Instant;
    use smoltcp::wire::HardwareAddress;

    let _guard = nonos_libc::serial();
    *state::globals::NET.lock() = None;
    let attach = |port| {
        let mut dev = Loopback::new(Medium::Ip);
        let link = Interface::new(Config::new(HardwareAddress::Ip), &mut dev, Instant::ZERO);
        state::store::store((link, device::NicDevice { port }));
    };
    let leased = state::types::Lease {
        ip: [10, 0, 2, 15],
        prefix: 24,
        gw: [10, 0, 2, 2],
        dns: [10, 0, 2, 3],
        secs: 3600,
        bound: true,
    };
    attach(7);
    state::set_lease(Some(leased));
    assert!(state::lease().is_some(), "the lease of the first link");
    attach(9);
    assert!(state::lease().is_none(), "the replaced link's lease went with it");
    *state::globals::NET.lock() = None;
}
