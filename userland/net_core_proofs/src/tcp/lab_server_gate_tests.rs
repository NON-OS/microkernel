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

//! The stream of the recon probe to its lab server, decided twice on its way
//! out: net.sockets (lab_route.rs) lets it leave directly off the Direct
//! route, and net.tcp must then let net.sockets open it and keep it, or the
//! probe hears only that it is not connected. A connect net.sockets sends
//! directly is one net.core lets through, in a recon-lab-route build; a
//! release gate holds the lab address to the route.

use super::listeners::gate::{conn_may_stay_to, connect_allowed_to};
use nonos_policy_proto::route;
use smoltcp::wire::{IpAddress, Ipv4Address};

/// The one type the net.sockets decision names, as lab_route.rs asks it.
mod addr_route {
    #[derive(Debug, PartialEq, Eq)]
    pub enum Way {
        Direct,
    }
}
/// The net.sockets decision as it stands.
#[path = "../../../capsule_net_sockets/src/server/handlers/lab_route.rs"]
mod lab_route;

use lab_route::{lab_way, LAB_AT, LAB_PORT};

/// net.sockets as the service registry names it, never a carrier.
const SOCKETS: u32 = 61;
const CARRIERS: [Option<u32>; 2] = [Some(41), Some(42)];

/// Every choice off Direct: Nym, Tor, and a byte the build does not know.
fn off_direct() -> [crate::route_choice::Choice; 3] {
    let c = |b| crate::route_choice::choice(Some(b)).choice;
    [c(route::NYM), c(route::TOR), c(route::DIRECT.wrapping_add(0x40))]
}

fn ip(a: [u8; 4]) -> IpAddress {
    IpAddress::Ipv4(Ipv4Address::from(a))
}

/// What net.tcp answers net.sockets for a connect to `at`, and whether the
/// connection then stays.
fn net_core(chosen: crate::route_choice::Choice, at: [u8; 4], port: u16) -> (bool, bool) {
    let open = connect_allowed_to(SOCKETS, &CARRIERS, chosen, ip(at), port);
    let stays = conn_may_stay_to(SOCKETS, false, &CARRIERS, chosen, Some((ip(at), port)));
    (open, stays)
}

#[cfg(feature = "recon-lab-route")]
#[test]
fn net_core_lets_through_the_stream_net_sockets_sends_directly() {
    assert_eq!(lab_way(false, true, Some(LAB_AT), LAB_PORT), Some(addr_route::Way::Direct));
    for chosen in off_direct() {
        assert!(!chosen.is_direct());
        assert_eq!(net_core(chosen, LAB_AT, LAB_PORT), (true, true), "{chosen:?}");
    }
}

#[cfg(not(feature = "recon-lab-route"))]
#[test]
fn a_release_gate_holds_the_lab_server_to_the_route() {
    for chosen in off_direct() {
        assert_eq!(net_core(chosen, LAB_AT, LAB_PORT), (false, false), "{chosen:?}");
    }
}

#[test]
fn no_other_port_or_neighbour_of_the_lab_server_is_let_through() {
    let near = [LAB_AT[0], LAB_AT[1], LAB_AT[2], LAB_AT[3] + 1];
    for chosen in off_direct() {
        for (at, port) in [(LAB_AT, LAB_PORT - 1), (LAB_AT, LAB_PORT + 1), (near, LAB_PORT)] {
            assert_eq!(lab_way(false, true, Some(at), port), None);
            assert_eq!(net_core(chosen, at, port), (false, false), "{at:?}:{port}");
        }
    }
    let taken =
        conn_may_stay_to(SOCKETS, true, &CARRIERS, off_direct()[0], Some((ip(LAB_AT), LAB_PORT)));
    assert!(!taken, "a connection a listener took is held to the route");
}

/// net.core builds the arm whenever net.sockets does, so a development
/// image never lets the stream out of one and refuses it in the other.
#[test]
fn both_capsules_carry_the_feature_in_the_same_builds() {
    let feats = |mk: &str| {
        let line = mk.lines().find(|l| l.starts_with("CAPSULE_DEV_CARGO_FEATURES")).unwrap_or("");
        line.contains("recon-lab-route")
    };
    let sockets = feats(include_str!("../../../capsule_net_sockets/Capsule.mk"));
    let core = feats(include_str!("../../../capsule_net_core/Capsule.mk"));
    assert!(sockets, "net.sockets carries the lab route");
    assert_eq!(core, sockets, "net.core answers what net.sockets sends");
    let dev = include_str!("../../../../tools/nix/capsules-dev.json");
    for slug in ["net-sockets", "net-core"] {
        let at = dev.find(&format!("\"slug\": \"{slug}\"")).unwrap_or_else(|| panic!("{slug}"));
        let entry = &dev[at..at + dev[at..].find('}').unwrap()];
        assert!(entry.contains("recon-lab-route"), "{slug} in capsules-dev.json");
    }
}
