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

//! Any bytes as the reply of the server the lease named to net.core's
//! lookup, its query's id put first so the bytes are read past the header:
//! smoltcp's DNS socket and net.core's asks never panic on them, and an
//! address the lookup ends with is four bytes the reply carried.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_core_proofs::dns::one_reply::{lookup, Reply};
use net_core_proofs::dns::verdict::Found;

fuzz_target!(|data: &[u8]| {
    let mut sent = Vec::new();
    let e = lookup(|q| {
        let mut dns = data.to_vec();
        for (b, id) in dns.iter_mut().zip(q.txid()) {
            *b = id;
        }
        sent = dns.clone();
        vec![Reply::from_server(q, dns)]
    });
    if let Found::Address(ip) = e.found {
        assert!(sent.windows(4).any(|w| w == ip), "{ip:?} was not in the reply");
    }
    assert_eq!(e.elsewhere, 0);
});
