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

//! Certificates refused, and a live consensus checked for its quorum.

use super::{anchored, certs, SERVED};
use crate::directory::authority::{AUTHORITIES, REQUIRED_SIGNATURES};
use crate::directory::consensus::parse as parse_consensus;
use crate::directory::verify::{check, parse, quorum, AnchorError, AuthorityCert};
use crate::vectors::TOR_CERTS;
use alloc::vec::Vec;

#[test]
fn a_certificate_for_no_pinned_identity_is_refused_by_every_authority() {
    let all = certs(TOR_CERTS);
    let strangers: Vec<_> =
        all.iter().filter(|(raw, cert)| anchored(raw, cert).is_none()).collect();
    // Seven well formed, self-certified certificates of keys no authority holds.
    assert_eq!(strangers.len(), 7);
    for (raw, cert) in strangers {
        for a in AUTHORITIES {
            assert_eq!(check(cert, raw, &a.v3ident, SERVED), Err(AnchorError::WrongAuthority));
        }
    }
}

#[test]
fn a_pinned_certificate_with_one_byte_changed_is_refused() {
    let all = certs(TOR_CERTS);
    let (raw, _) = all.iter().find(|(raw, cert)| anchored(raw, cert).is_some()).expect("one");
    let mut bent = raw.to_vec();
    let at = bent.windows(17).position(|w| w == b"dir-key-published").expect("published") + 20;
    bent[at] ^= 1;
    let cert = parse(&bent).expect("still parses");
    assert!(AUTHORITIES.iter().all(|a| check(&cert, &bent, &a.v3ident, SERVED).is_err()));
}

/*
 * A whole consensus is 3.4 MB and does not belong in the tree. Fetch one
 * with `curl -o cons http://131.188.40.189/tor/status-vote/current/
 * consensus-microdesc` and point ANON_LIVE_CONSENSUS at it; the
 * certificates of the same hour come from /tor/keys/all, here
 * TOR_CERTS, so the two have to be fetched together.
 */
#[test]
fn a_live_consensus_carries_a_quorum_the_pinned_certificates_verify() {
    let Ok(path) = std::env::var("ANON_LIVE_CONSENSUS") else { return };
    let body = std::fs::read(path).expect("the live consensus reads");
    let doc = parse_consensus(&body).expect("a live consensus parses");
    let held: Vec<(usize, AuthorityCert)> = certs(TOR_CERTS)
        .into_iter()
        .filter_map(|(raw, cert)| anchored(raw, &cert).map(|i| (i, cert)))
        .collect();
    let signed = quorum(&doc, &body, &held).expect("a quorum verifies");
    assert!(signed >= REQUIRED_SIGNATURES, "{signed} signatures");
    assert_eq!(signed, 9, "every authority signed this hour's consensus");
}
