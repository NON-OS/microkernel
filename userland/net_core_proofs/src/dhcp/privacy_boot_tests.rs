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

//! What a boot lets leave, checked without booting: the one way a frame
//! leaves net.core, its own stack polled for ten minutes as the serve loop
//! polls it, and every request an app can make of it, on a boot where the
//! person chose no network and on one where they chose Tor. With no cable
//! or Wi-Fi up, nothing leaves at all; once one is, net.core's DHCP client
//! alone speaks in the clear, and only a transport opens a connection.

use smoltcp::wire::{IpAddress, Ipv4Address};

use super::quiet_tests::{dhcp, quiet_boot};
use crate::dns::route_gate::clear_lookup_allowed;
use crate::route_choice::{choice, Choice};
use crate::tcp::listeners::gate::{carrier, connect_allowed_to, listen_allowed};
use crate::{ip, udp};
use nonos_policy_proto::route;

const NYM: u32 = 41;
const ANON: u32 = 42;
const SOCKETS: u32 = 31;
const NTP: u32 = 55;
const APPS: [u32; 4] = [77, SOCKETS, NTP, 0];

const NET_CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_net_core/src");

fn sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let rel = p.strip_prefix(NET_CORE).unwrap().display().to_string();
                out.push((rel, std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(std::path::Path::new(NET_CORE), &mut out);
    out
}

/// The files of net.core whose code, comments aside, holds `needle`.
fn holding(all: &[(String, String)], needle: &str) -> Vec<String> {
    let code = |s: &str| -> String {
        s.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
    };
    let mut found: Vec<String> =
        all.iter().filter(|(_, s)| code(s).contains(needle)).map(|(p, _)| p.clone()).collect();
    found.sort();
    found
}

/*
 * Every frame is handed to the card by one function, noted in the sent
 * ledger first; the device it is sent from is made only when the stack is
 * built, and the stack is built only for a link the driver says is up. So a
 * boot with no cable in and no Wi-Fi joined puts nothing on any wire.
 */
#[test]
fn no_frame_of_any_kind_leaves_before_a_cable_or_wi_fi_is_up() {
    let all = sources();
    let tx = &all.iter().find(|(p, _)| p == "device/tx.rs").unwrap().1;
    assert!(tx.contains(
        "pub fn send_frame(port: u32, frame: &[u8]) -> bool {\n    crate::sent::note(frame);"
    ));
    assert_eq!(
        holding(&all, "OP_TX_PACKET"),
        ["device/tx.rs", "protocol/ops.rs"].map(String::from).to_vec()
    );
    assert_eq!(
        holding(&all, "send_frame("),
        ["device/tx.rs", "device/tx_hold.rs"].map(String::from).to_vec()
    );
    let mut made = holding(&all, "NicDevice {");
    made.retain(|p| p != "device/types.rs" && p != "device/nic_device.rs");
    assert_eq!(made, ["iface/build.rs".to_string()]);
    assert_eq!(holding(&all, "build::build("), ["setup/reevaluate.rs".to_string()]);
    let re = &all.iter().find(|(p, _)| p == "setup/reevaluate.rs").unwrap().1;
    let found = re
        .find("let Some((best, name)) = discover_nic() else {\n        return;\n    };")
        .expect("the link first");
    assert!(found < re.find("build::build(").unwrap());
    let discover = &all.iter().find(|(p, _)| p == "setup/discover.rs").unwrap().1;
    // The one port a pass hands back is set in the arm of an up link alone.
    assert_eq!(discover.matches("found = (port, name);").count(), 1);
    let up = discover.find("Some(true) => {").expect("an up link");
    assert!(up < discover.find("found = (port, name);").unwrap());
    assert!(discover.contains("bound.map(|_| found)"));
}

/// Every clear request an app can make of net.core on `chosen`, refused,
/// and a connection opened by the transport that carries `chosen` alone:
/// net.anon on Tor, net.nym on Nym, and no app.
fn only_its_transport_connects_on(chosen: Choice) {
    let transports = carrier(chosen, Some(NYM), Some(ANON));
    assert!(!chosen.is_direct());
    assert!(!clear_lookup_allowed(chosen), "a name asked in the clear");
    assert!(!udp::route_gate::clear_send_allowed(chosen), "a datagram: NTP or any other");
    assert!(!ip::route_gate::clear_send_allowed(chosen), "an ICMP message");
    assert!(!listen_allowed(SOCKETS, Some(SOCKETS), chosen), "a listener");
    let far = IpAddress::Ipv4(Ipv4Address::new(93, 184, 216, 34));
    let (carries, other) = if chosen == Choice::Tor { (ANON, NYM) } else { (NYM, ANON) };
    for pid in APPS.into_iter().chain([other]) {
        for port in [53, 80, 123, 443, 853, 1789, 9001] {
            assert!(
                !connect_allowed_to(pid, &transports, chosen, far, port),
                "pid {pid} to port {port}"
            );
        }
    }
    assert!(connect_allowed_to(carries, &transports, chosen, far, 443));
}

/// Every frame net.core's own stack sends in ten minutes on a link that
/// answers nothing, with and without a lease's DNS socket, is DHCP.
fn only_dhcp_leaves_the_stack() {
    for dns in [None, Some([10, 0, 2, 3])] {
        let frames = quiet_boot(dns);
        assert!(!frames.is_empty(), "the DHCP client asks for a lease once a link is up");
        assert_eq!(frames.iter().filter(|f| !dhcp(f)).count(), 0, "{dns:?}");
    }
}

/*
 * The person chose nothing: the store holds no choice, one this build does
 * not know, or did not answer. That is never Direct, so no lookup, no time
 * server, no datagram and no connection of an app leaves; only the DHCP
 * client speaks, and only once a cable or Wi-Fi is up.
 */
#[test]
fn with_no_network_chosen_only_dhcp_leaves_once_a_link_is_up() {
    for stored in [None, Some(0xFF), Some(route::DIRECT.wrapping_add(7))] {
        only_its_transport_connects_on(choice(stored).choice);
    }
    only_dhcp_leaves_the_stack();
}

/*
 * The person chose Tor: nothing is asked or sent in the clear, and nothing
 * connects but net.anon, which carries the route: no app, and not net.nym.
 * The person chose Nym: the same, with net.nym alone.
 */
#[test]
fn with_tor_chosen_nothing_leaves_outside_tor_and_with_nym_outside_nym() {
    let tor = choice(Some(route::TOR)).choice;
    assert_eq!(tor, Choice::Tor);
    only_its_transport_connects_on(tor);
    let nym = choice(Some(route::NYM)).choice;
    assert_eq!(nym, Choice::Nym);
    only_its_transport_connects_on(nym);
    only_dhcp_leaves_the_stack();
}

/*
 * Every gate that lets a transport reach an address takes its transports
 * from the one place that names the chosen route's alone.
 */
#[test]
fn every_gate_names_the_chosen_routes_transport_alone() {
    let all = sources();
    let listen = &all.iter().find(|(p, _)| p == "server/handlers/tcp/listen.rs").unwrap().1;
    assert!(listen.contains(
        "pub fn transports(chosen: crate::route_choice::Choice) -> [Option<u32>; 2] {\n    gate::carrier(chosen, service_pid(b\"net.nym\"), service_pid(b\"net.anon\"))\n}"
    ));
    assert_eq!(
        holding(&all, "service_pid(b\"net.nym\")"),
        ["server/handlers/tcp/listen.rs".to_string()]
    );
    for (p, s) in &all {
        assert!(!s.contains("transports()"), "{p} names both transports whatever the route");
    }
}
