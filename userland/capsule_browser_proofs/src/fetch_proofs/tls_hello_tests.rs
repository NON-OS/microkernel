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

//! The ClientHello the browser sends is Tor's link one, the hello the
//! browser has always sent: two suites and five extensions, so the
//! fingerprint a site reads is unchanged until a browser's own capture
//! replaces it.

use super::fetch_fixtures::{step, url_of};
use super::fetch_wire::FakeWire;
use crate::browser::fetch::types::{Fetch, Phase};

/// The cipher suites and extension types of the ClientHello in `record`.
fn shape(record: &[u8]) -> (Vec<u16>, Vec<u16>) {
    let be = |at: usize| u16::from_be_bytes([record[at], record[at + 1]]);
    // Record header (5), handshake header (4), version (2), random (32).
    let mut at = 5 + 4 + 2 + 32;
    at += 1 + record[at] as usize;
    let suites_len = be(at) as usize;
    let suites = (0..suites_len / 2).map(|i| be(at + 2 + 2 * i)).collect();
    at += 2 + suites_len;
    at += 1 + record[at] as usize;
    let end = at + 2 + be(at) as usize;
    let (mut types, mut pos) = (Vec::new(), at + 2);
    while pos + 4 <= end {
        types.push(be(pos));
        pos += 4 + be(pos + 2) as usize;
    }
    (suites, types)
}

#[test]
fn the_browser_sends_the_link_hello() {
    let mut w = FakeWire::at(1_000);
    w.rtc = Some(20261224014300);
    let mut f = Fetch::new(url_of("https://example.com/"), 7, Phase::TlsHello, 1_000);
    step(&mut w, &mut f);
    let (suites, types) = shape(&w.sent_on(7));
    assert_eq!(suites, [0x1303, 0x1301]);
    assert_eq!(types, [0, 43, 10, 13, 51], "SNI, versions, groups, schemes, key share");
}
