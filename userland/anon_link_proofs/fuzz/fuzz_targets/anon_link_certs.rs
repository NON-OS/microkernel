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

//! The link's proof of who a relay is, over hostile bytes. Every reader
//! runs without panicking; a CERTS cell splits into exactly the entries it
//! counts, each the bytes its length names; VERSIONS agrees only on the
//! highest version both ends list; and no CERTS cell binds the captured TLS
//! certificate to an identity it was not signed for: that would be a
//! forged relay.

#![no_main]

use anon_link_proofs::link::bind::bind;
use anon_link_proofs::link::certs::split;
use anon_link_proofs::link::constants::LINK_VERSIONS;
use anon_link_proofs::link::ed_cert::parse;
use anon_link_proofs::link::versions::negotiate;
use anon_link_proofs::vectors::{CAPTURED_AT, LEAF};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Some(entries) = split(data) {
        let mut at = 1usize;
        let mut count = 0usize;
        for entry in entries {
            let len = usize::from(u16::from_be_bytes([data[at + 1], data[at + 2]]));
            assert_eq!(entry.cert_type, data[at], "an entry of another type");
            assert_eq!(entry.body, &data[at + 3..at + 3 + len], "an entry of other bytes");
            at += 3 + len;
            count += 1;
            let _ = parse(entry.body);
        }
        assert_eq!(count, usize::from(data[0]), "not the entries the cell counts");
    }
    let offered = data.chunks_exact(2).map(|p| u16::from_be_bytes([p[0], p[1]]));
    let both = offered.filter(|v| LINK_VERSIONS.contains(v)).max();
    assert_eq!(negotiate(data), both, "a version both ends do not list, or not the highest");
    let _ = parse(data);
    assert!(
        bind(data, LEAF, &[0x42; 32], CAPTURED_AT).is_err(),
        "a relay bound to an identity it does not hold"
    );
    assert!(bind(data, data, &[0x42; 32], CAPTURED_AT).is_err());
});
