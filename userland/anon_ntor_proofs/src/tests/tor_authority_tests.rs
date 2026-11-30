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
//! Authority cert.
//! The trust root is the Tor network's: each of the nine pinned v3
//! identities is the identity key of a real, self-certified authority
//! certificate, every other certificate is refused, and a live consensus
//! carries a quorum of signatures those certificates verify.

use alloc::vec::Vec;

use crate::directory::authority::AUTHORITIES;
use crate::directory::verify::{check, parse, AuthorityCert};
use crate::vectors::TOR_CERTS;

/// 2026-11-27 14:00:00 UTC, when the vectors were served.
const SERVED: u64 = 1_795_788_000;

/// Each certificate in a /tor/keys/all body, with its own bytes.
fn certs(body: &[u8]) -> Vec<(&[u8], AuthorityCert)> {
    let mut starts: Vec<usize> = Vec::new();
    let mark = b"dir-key-certificate-version";
    for i in 0..body.len().saturating_sub(mark.len()) {
        if (i == 0 || body[i - 1] == b'\n') && body[i..].starts_with(mark) {
            starts.push(i);
        }
    }
    starts.push(body.len());
    starts
        .windows(2)
        .map(|w| &body[w[0]..w[1]])
        .map(|b| (b, parse(b).expect("a served certificate parses")))
        .collect()
}

/// The index of the pinned authority a certificate anchors to, if any.
fn anchored(raw: &[u8], cert: &AuthorityCert) -> Option<usize> {
    AUTHORITIES.iter().position(|a| check(cert, raw, &a.v3ident, SERVED).is_ok())
}

#[test]
fn every_pinned_identity_anchors_a_real_certificate() {
    let all = certs(TOR_CERTS);
    assert_eq!(all.len(), 16);
    let mut found = [false; 9];
    for (raw, cert) in &all {
        if let Some(i) = anchored(raw, cert) {
            found[i] = true;
        }
    }
    assert_eq!(AUTHORITIES.len(), 9);
    assert_eq!(found, [true; 9], "an authority with no certificate could never sign");
}

#[path = "tor_authority_more_tests.rs"]
mod tor_authority_more_tests;
