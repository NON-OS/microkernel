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

//! Bytes a hostile beacon node might send, read as each answer settle
//! asks for. Nothing panics; whatever parses holds to the shapes the types
//! promise: a committee of exactly COMMITTEE keys, extra data of at most 32
//! bytes, and no more updates than UPDATES_MOST.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_beacon_light::{
    parse_bootstrap, parse_finality, parse_updates, LightHeader, COMMITTEE, UPDATES_MOST,
};

fn holds(h: &LightHeader) {
    assert!(h.execution.extra_data.len() <= 32);
    let _ = h.beacon.root();
    let _ = h.holds_execution();
}

fuzz_target!(|data: &[u8]| {
    if let Ok(b) = parse_bootstrap(data) {
        assert_eq!(b.committee.pubkeys.len(), COMMITTEE);
        holds(&b.header);
    }
    if let Ok(u) = parse_finality(data) {
        assert!(u.next.is_none());
        holds(&u.attested);
        holds(&u.finalized);
    }
    if let Ok(all) = parse_updates(data) {
        assert!(all.len() <= UPDATES_MOST);
        for u in &all {
            assert!(u.next.is_some());
            holds(&u.attested);
        }
    }
});
