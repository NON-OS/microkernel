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

//! Any bytes as a gateway record, and any name and port written into one,
//! read by `tls_entry` as it ships (`directory_sync/api/tls_entry.rs`): an
//! entry is taken only with a name a certificate can carry, kept whole, two
//! RFC 1123 labels or more, the last one holding a letter, so no address
//! literal; and a port in range; and an entry written back as a record reads
//! back the same. A record built from a name and a port is taken exactly
//! when the name and the port hold.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nym_topology_proofs::directory_sync::api::tls_entry::{dns_name, tls_entry};
use nym_topology_proofs::topology::TLS_HOST_MAX;

/// The name rule, written apart from the one it checks.
fn carried(n: &[u8]) -> bool {
    let labels: Vec<&[u8]> = n.split(|&b| b == b'.').collect();
    let label_ok = |l: &&[u8]| {
        (1..=63).contains(&l.len())
            && l.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'-')
            && l[0] != b'-'
            && l[l.len() - 1] != b'-'
    };
    !n.is_empty()
        && n.len() <= TLS_HOST_MAX
        && labels.len() >= 2
        && labels.iter().all(label_ok)
        && labels.last().is_some_and(|l| l.iter().any(u8::is_ascii_alphabetic))
}

fn record(host: &[u8], port: u64) -> Vec<u8> {
    let mut r = br#"{"entry":{"hostname":""#.to_vec();
    r.extend_from_slice(host);
    r.extend_from_slice(format!(r#"","wss_port":{port}}}}}"#).as_bytes());
    r
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    if pick & 1 == 0 {
        // Any bytes as the record itself.
        if let Some(e) = tls_entry(rest) {
            assert!(carried(e.host()) && e.port != 0, "an entry no certificate carries");
            let back = tls_entry(&record(e.host(), u64::from(e.port)));
            assert!(back == Some(e), "written back");
        }
        return;
    }
    // A name and a port, the port first, written into a record.
    let Some((p, host)) = rest.split_first_chunk::<3>() else { return };
    let port = u64::from(p[0]) | u64::from(p[1]) << 8 | u64::from(p[2] & 1) << 16;
    if host.iter().any(|&b| b == b'"' || b == b'\\' || b < 0x20) {
        return;
    }
    assert_eq!(dns_name(host), carried(host), "the name rule on {host:?}");
    let want = carried(host) && (1..=65535).contains(&port);
    let got = tls_entry(&record(host, port));
    assert_eq!(got.is_some(), want, "{host:?} port {port}");
    if let Some(e) = got {
        assert!(e.host() == host && u64::from(e.port) == port, "kept whole");
    }
});
