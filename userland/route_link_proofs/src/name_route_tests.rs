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

//! A name is looked up only on the route the person chose. For each choice
//! the policy store can give (Direct where built, Tor, Nym, and the unknown
//! byte and the unread store, both the Nym mixnet), every gate a lookup in
//! the clear passes is asked: the resolvers of net.core and net.dns, a raw
//! datagram through net.core, a connect by name in net.sockets, the time
//! sync of net.ntp and the captive check. Off Direct each refuses before
//! anything leaves, and says so in words; a mixnet socket is never handed a
//! name. Offline, a lookup no server answers is "no DNS", not a name error.

use nonos_policy_proto::route::{DIRECT, NYM, TOR};

use crate::core_dns_gate::clear_lookup_allowed;
use crate::core_udp_gate::clear_send_allowed;
use crate::direct_only::direct_refused;
use crate::dns_lookup_route::lookup_route;
use crate::host_target::{host_target, lookup_status};
use crate::ntp_decide::{skip_line, step, Step};
use crate::protocol::{E_BAD_ADDR, E_NAME_REFUSED, E_NOT_DIRECT, E_NO_DNS};
use crate::protocol::{OP_RESOLVE_A, OP_RESOLVE_AAAA};
use crate::route_choice::{choice, Chosen};

/// Every value the store can hold, and a store that did not answer.
fn modes() -> impl Iterator<Item = Option<u8>> {
    core::iter::once(None).chain((0..=u8::MAX).map(Some))
}

/// Whether `stored` is Direct in this build.
fn direct(stored: Option<u8>) -> bool {
    stored == Some(DIRECT) && cfg!(feature = "direct-route")
}

fn chosen(stored: Option<u8>) -> Chosen {
    choice(stored)
}

/// A resolver that fails the test if it is asked.
fn never(host: &[u8]) -> Result<[u8; 4], u16> {
    panic!("{} was looked up", String::from_utf8_lossy(host))
}

#[test]
fn each_resolver_answers_only_on_direct() {
    for stored in modes() {
        let c = chosen(stored).choice;
        assert_eq!(clear_lookup_allowed(c), direct(stored), "net.core, {stored:?}");
        for op in [OP_RESOLVE_A, OP_RESOLVE_AAAA] {
            let want = if direct(stored) { Ok(()) } else { Err(E_NOT_DIRECT) };
            assert_eq!(lookup_route(op, || c.is_direct()), want, "net.dns op {op}, {stored:?}");
        }
    }
}

#[test]
fn no_datagram_leaves_in_the_clear_off_direct() {
    // A query a program writes itself to port 53 is a datagram like any other.
    for stored in modes() {
        assert_eq!(clear_send_allowed(chosen(stored).choice), direct(stored), "{stored:?}");
    }
}

#[test]
fn a_connect_by_name_resolves_only_on_direct() {
    for stored in modes() {
        let is_direct = || chosen(stored).choice.is_direct();
        if direct(stored) {
            assert_eq!(
                host_target(false, b"example.org", is_direct, |_| Ok([93, 184, 215, 14])),
                Ok([93, 184, 215, 14])
            );
        } else {
            assert_eq!(
                host_target(false, b"example.org", is_direct, never),
                Err(E_NAME_REFUSED),
                "{stored:?}"
            );
        }
        // A mixnet socket is never handed a name, whatever the choice.
        let asked = || panic!("a mixnet socket asked the route for a name");
        assert_eq!(host_target(true, b"example.org", asked, never), Err(E_NAME_REFUSED));
        // An address written as one is no lookup at all.
        assert_eq!(host_target(true, b"10.0.0.1", asked, never), Ok([10, 0, 0, 1]));
    }
}

#[test]
fn time_sync_asks_only_on_direct_and_says_why_otherwise() {
    for stored in modes() {
        match step(direct_refused(chosen(stored)), None) {
            Step::Sync => assert!(direct(stored), "a time server was asked under {stored:?}"),
            Step::Skip { why, log } => {
                assert!(!direct(stored) && log, "{stored:?}");
                let line = skip_line(why);
                assert!(line.starts_with("[NTP] time sync skipped: "), "{line}");
                assert!(line.contains("anonymous"), "the words name the network: {line}");
            }
        }
    }
    for (stored, words) in
        [(Some(TOR), "Tor"), (Some(NYM), "Nym mixnet"), (None, "could not be read")]
    {
        assert!(direct_refused(chosen(stored)).is_some_and(|w| w.contains(words)), "{stored:?}");
    }
}

#[test]
fn offline_a_lookup_no_server_answers_is_no_dns() {
    // net.dns unanswered (its envelope 15) or saying no upstream answered (6).
    assert_eq!(lookup_status(15), E_NO_DNS);
    assert_eq!(lookup_status(6), E_NO_DNS);
    assert_eq!(lookup_status(3), E_BAD_ADDR, "a name with no address is a name error");
    if cfg!(feature = "direct-route") {
        let is_direct = || chosen(Some(DIRECT)).choice.is_direct();
        assert_eq!(host_target(false, b"example.org", is_direct, |_| Err(15)), Err(E_NO_DNS));
    }
}

const REACH: &str = include_str!("../../capsule_net_core/src/server/handlers/dns/reach.rs");
const REACH_NOW: &str = include_str!("../../capsule_net_core/src/server/handlers/dns/reach_now.rs");
const SETTLE: &str = include_str!("../../capsule_net_core/src/server/handlers/dns/settle.rs");

/* The captive check asks nothing of its own: it is noted only as a lookup
 * an app asked settles, and that lookup passed the gate above. */
#[test]
fn the_captive_check_sends_nothing() {
    for (name, src) in [("reach.rs", REACH), ("reach_now.rs", REACH_NOW)] {
        let code: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && !l.trim_start().starts_with("///"))
            .collect::<Vec<_>>()
            .join("\n");
        for send in ["send", "udp", "socket", "start_query", "ask(", "ipc_", "mk_"] {
            assert!(!code.contains(send), "{name} holds {send:?}");
        }
    }
    assert!(REACH.contains("net.core sends nothing of its own to find out"));
    assert!(SETTLE.contains("note(outcome("), "noted as an asked lookup ends");
}

/* Only the stack, the two resolvers, time sync and net.sockets may reach
 * net.udp, and each of them is gated above: no other capsule can put a
 * query on the wire past the resolvers. */
const CAPSULE_MKS: &str = "userland/*/Capsule.mk";

#[test]
fn only_gated_capsules_reach_udp() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut reach = Vec::new();
    for entry in std::fs::read_dir(&root).expect("userland") {
        let mk = entry.expect("an entry").path().join("Capsule.mk");
        let Ok(text) = std::fs::read_to_string(&mk) else { continue };
        let Some(line) = text.lines().find(|l| l.starts_with("CAPSULE_IPC_PEERS")) else {
            continue;
        };
        let peers = line.split(":=").nth(1).unwrap_or_default();
        if peers.split_whitespace().any(|p| p == "net.udp" || p == "net.*" || p == "*") {
            let dir =
                mk.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().into_owned());
            reach.push(dir.unwrap_or_default());
        }
    }
    assert!(!reach.is_empty(), "no {CAPSULE_MKS} names net.udp");
    reach.sort();
    let gated = [
        "capsule_net_core",
        "capsule_net_dns",
        "capsule_net_ip",
        "capsule_net_ntp",
        "capsule_net_sockets",
    ];
    assert_eq!(reach, gated);
}
