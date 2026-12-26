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

//! The lab server exception of net.sockets (handlers/lab_route.rs), as a
//! recon-lab-route build holds it off Direct: the stream of the recon probe
//! to LAB_AT:LAB_PORT leaves directly, and every other private address, every
//! other port, a datagram and a mixnet socket are decided by addr_route as
//! before. The feature is a development capsule one; no release profile
//! builds it (scripts/check_devnet_feature.py, the dev-features-release check).

use crate::protocol::{E_BAD_ADDR, E_NO_TRANSPORT};
use crate::server::handlers::addr_route::{addr_route, Way};
use crate::server::handlers::lab_route::{lab_way, LAB_AT, LAB_PORT};
use crate::server::handlers::local_dest::local_only;

const CHOSEN: &str = include_str!("../../capsule_net_sockets/src/server/handlers/route_chosen.rs");
const HANDLERS: &str = include_str!("../../capsule_net_sockets/src/server/handlers/mod.rs");
const CARGO: &str = include_str!("../../capsule_net_sockets/Cargo.toml");
const MK: &str = include_str!("../../capsule_net_sockets/Capsule.mk");

/// connect_way of a recon-lab-route build off Direct, in the order it asks.
fn off_direct(mixnet: bool, stream: bool, dest: [u8; 4], port: u16) -> Way {
    lab_way(mixnet, stream, Some(dest), port)
        .unwrap_or_else(|| addr_route(mixnet, stream, Some(dest), || false))
}

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn only_the_stream_to_the_lab_server_leaves_directly() {
    assert_eq!((LAB_AT, LAB_PORT), ([10, 0, 2, 2], 18082));
    assert_eq!(off_direct(false, true, LAB_AT, LAB_PORT), Way::Direct);
    assert_eq!(
        off_direct(false, false, LAB_AT, LAB_PORT),
        Way::Refused(E_NO_TRANSPORT),
        "datagram"
    );
    assert_eq!(lab_way(true, false, Some(LAB_AT), LAB_PORT), None, "a mixnet socket is not it");
    assert_eq!(lab_way(false, true, None, LAB_PORT), None, "a name is not it");
}

#[test]
fn every_other_port_of_the_lab_host_stays_refused() {
    for port in (0..=u16::MAX).filter(|p| *p != LAB_PORT) {
        assert_eq!(off_direct(false, true, LAB_AT, port), Way::Refused(E_BAD_ADDR), "port {port}");
    }
}

#[test]
fn every_other_private_address_stays_refused_at_the_lab_port() {
    let mut seen = 0u32;
    let mut check = |ip: [u8; 4]| {
        if ip == LAB_AT {
            return;
        }
        assert!(local_only(ip), "{ip:?} is private");
        // 127/8 stays on this machine, carried by the loopback as before.
        let want = if ip[0] == 127 { Way::Loopback } else { Way::Refused(E_BAD_ADDR) };
        for port in [LAB_PORT, 80, 443, 18081, 18083] {
            assert_eq!(off_direct(false, true, ip, port), want, "{ip:?}:{port}");
        }
        seen += 1;
    };
    // Every address that shares the first two octets of the lab host, the
    // user network of QEMU among them.
    for c in 0..=255u8 {
        for d in 0..=255u8 {
            check([10, 0, c, d]);
        }
    }
    // Each other private, local or reserved range, by its ends and the
    // addresses one octet from the lab server's.
    for ip in [
        [10, 1, 2, 2],
        [10, 255, 255, 255],
        [2, 0, 2, 10],
        [10, 0, 2, 3],
        [10, 0, 3, 2],
        [0, 0, 0, 0],
        [100, 64, 0, 1],
        [100, 127, 255, 255],
        [127, 0, 0, 1],
        [169, 254, 2, 2],
        [172, 16, 0, 1],
        [172, 31, 255, 255],
        [192, 168, 0, 1],
        [192, 168, 2, 2],
        [224, 0, 0, 1],
        [255, 255, 255, 255],
    ] {
        if local_only(ip) {
            check(ip);
        } else {
            assert_eq!(
                off_direct(false, true, ip, LAB_PORT),
                Way::Tunnel,
                "{ip:?} goes through a tunnel"
            );
        }
    }
    assert!(seen > 65_000);
}

#[test]
fn the_lab_branch_is_a_development_feature_asked_before_the_route() {
    let branch = "#[cfg(feature = \"recon-lab-route\")]\n    if let Some(way) = super::lab_route::lab_way(mixnet, stream, dest, port) {\n        return way;\n    }";
    assert!(
        at(CHOSEN, branch)
            < at(CHOSEN, "let way = addr_route(mixnet, stream, dest, || direct_chosen(pid));")
    );
    assert!(HANDLERS.contains("#[cfg(feature = \"recon-lab-route\")]\nmod lab_route;"));
    assert!(CARGO.contains("\nrecon-lab-route = []\n"), "it turns nothing else on");
    assert!(!CARGO.contains("default = ["), "no build turns it on by default");
    assert!(MK.contains("\nCAPSULE_DEV_CARGO_FEATURES := devnet,direct-route,recon-lab-route\n"));
    let other: Vec<&str> = MK
        .lines()
        .filter(|l| l.contains("recon-lab-route") && !l.starts_with("CAPSULE_DEV_CARGO_FEATURES "))
        .collect();
    assert!(other.is_empty(), "only the development set names it: {other:?}");
}
