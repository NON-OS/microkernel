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

//! No name goes to a resolver nobody chose. net.dns starts with none, and a
//! lookup before the network's lease names one is refused with
//! E_NO_RESOLVER before any query leaves; the lease is asked again first,
//! within a bound, so a net.dns that started before the lease finds it.

use crate::protocol::{E_NO_RESOLVER, E_OK};
use crate::state::{set_upstream, NO_UPSTREAM};
use crate::upstream::{answer, fresh, queries, resolve_a, script, Datagram, SERVER};

#[test]
fn with_no_resolver_a_lookup_is_refused_and_nothing_is_sent() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer(q, [10, 0, 0, 1], 60))]);
    set_upstream(NO_UPSTREAM);
    assert_eq!(resolve_a("example.com"), (E_NO_RESOLVER, None));
    assert_eq!(queries(), 0, "a query left with no resolver");
    set_upstream(SERVER);
    assert_eq!(resolve_a("example.com"), (E_OK, Some([10, 0, 0, 1])));
    assert_eq!(queries(), 1);
}

#[test]
fn net_dns_starts_with_no_resolver_of_its_own() {
    let state = include_str!("../../../capsule_net_dns/src/state.rs");
    assert!(state.contains("static UPSTREAM: Mutex<[u8; 4]> = Mutex::new(NO_UPSTREAM);"));
    /* No public resolver is named anywhere in the capsule. */
    for src in [
        state,
        include_str!("../../../capsule_net_dns/src/dhcp_upstream.rs"),
        include_str!("../../../capsule_net_dns/src/server/handlers/resolve_common.rs"),
        include_str!("../../../capsule_net_dns/src/server/runner.rs"),
    ] {
        for public in
            ["[1, 1, 1, 1]", "[1, 0, 0, 1]", "[8, 8, 8, 8]", "[8, 8, 4, 4]", "[9, 9, 9, 9]"]
        {
            assert!(!src.contains(public), "{public} is named");
        }
    }
}

#[test]
fn a_lookup_with_no_resolver_asks_the_lease_again_within_a_bound() {
    let runner = include_str!("../../../capsule_net_dns/src/server/runner.rs");
    let ask = runner.find("crate::dhcp_upstream::apply();").expect("the lease is asked");
    let when = runner[..ask].rfind("upstream() == NO_UPSTREAM").expect("only with none");
    let dispatch = runner.find("match req.op {").expect("the dispatch");
    assert!(when < ask && ask < dispatch, "asked before the lookup runs");
    let status = include_str!("../../../capsule_net_dns/src/dhcp_upstream/status.rs");
    assert!(status.contains("const LEASE_MS: u64 = 500;"));
    assert!(status.contains("ipc_call(port as u64, &tx, &mut rx[..], LEASE_MS)"));
}
