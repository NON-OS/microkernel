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

//! The reason a refused certificate list is given, read after the refusal.

use super::cert_message_vectors::message;
use crate::cert_problem::{cert_problem, CertProblem};
use crate::cert_window::cert_window;
use crate::chain_walk::verify_chain;
use crate::example_ca::EXAMPLE_CA;
use crate::example_leaf::EXAMPLE_LEAF;

/* The leaf was served on 2026-09-20 and runs from 2026-07-29 to 2026-10-27. */
const INSIDE: u64 = 20260920000000;

#[test]
fn the_window_reads_the_same_fields_the_check_compares() {
    let (from, until) = cert_window(EXAMPLE_LEAF).expect("window");
    assert_eq!(from / 1_000_000, 20260729);
    assert_eq!(until / 1_000_000, 20261027);
    assert!(cert_window(&EXAMPLE_LEAF[..40]).is_none());
}
#[test]
fn an_issuer_whose_own_issuer_is_not_a_root_is_unknown() {
    /*
     * The name and both windows are in order. The intermediate was issued by
     * a root this store does not carry, and the walk refuses the pair for
     * exactly that, so that is the reason given.
     */
    let body = message(&[EXAMPLE_LEAF, EXAMPLE_CA]);
    assert_eq!(verify_chain(&body, b"example.com", INSIDE), Ok(false));
    assert_eq!(cert_problem(&body, b"example.com", INSIDE), Some(CertProblem::UnknownIssuer));
}
#[test]
fn another_name_is_named_as_a_mismatch() {
    let body = message(&[EXAMPLE_LEAF, EXAMPLE_CA]);
    assert_eq!(verify_chain(&body, b"example.org", INSIDE), Ok(false));
    assert_eq!(cert_problem(&body, b"example.org", INSIDE), Some(CertProblem::NameMismatch));
}
#[test]
fn a_leaf_that_is_no_certificate_is_unreadable_not_another_name() {
    /*
     * A list that frames well around a leaf that is no certificate: an
     * INTEGER, a SEQUENCE with nothing in it, the leaf cut in half, and one
     * whose TBS holds no key. None names a host, so none is said to be made
     * out to another name.
     */
    let half = &EXAMPLE_LEAF[..EXAMPLE_LEAF.len() / 2];
    let no_key: &[u8] = &[0x30, 0x07, 0x30, 0x05, 0x02, 0x01, 0x01, 0x05, 0x00];
    for leaf in [&[0x02, 0x01, 0x01][..], &[0x30, 0x00], half, no_key] {
        let body = message(&[leaf, EXAMPLE_CA]);
        for host in [&b"example.com"[..], b"example.org"] {
            assert_eq!(cert_problem(&body, host, INSIDE), Some(CertProblem::Unreadable));
        }
    }
}
#[test]
fn either_side_of_the_window_is_told_apart() {
    let body = message(&[EXAMPLE_LEAF, EXAMPLE_CA]);
    let (from, until) = cert_window(EXAMPLE_LEAF).expect("window");
    for (now, want) in [(from - 1, CertProblem::NotYetValid), (until + 1, CertProblem::Expired)] {
        assert_eq!(verify_chain(&body, b"example.com", now), Ok(false));
        assert_eq!(cert_problem(&body, b"example.com", now), Some(want));
    }
}

/* A site that vouches for itself: one certificate, named as its own
 * issuer, and in no trust store. The walk refuses it as it refuses any
 * unknown issuer, and the words say which it is. */
#[test]
fn one_certificate_that_issued_itself_is_self_signed() {
    use super::der_build::{certificate, general_names, key_holding};
    use crate::cert_problem::self_signed;
    let own = certificate(&key_holding(b"own key"), &general_names(&[(0x82, b"self.example")]));
    let alone = message(&[&own]);
    let at = 20260601000000;
    assert_eq!(verify_chain(&alone, b"self.example", at), Ok(false));
    assert_eq!(cert_problem(&alone, b"self.example", at), Some(CertProblem::UnknownIssuer));
    assert!(self_signed(&alone), "one certificate, its own issuer");
    assert!(!self_signed(&message(&[EXAMPLE_LEAF, EXAMPLE_CA])), "a chain is not");
    assert!(!self_signed(&message(&[EXAMPLE_LEAF])), "a leaf from another issuer is not");
    assert!(!self_signed(&message(&[&own, &own])), "two certificates are a chain");
    assert!(
        !self_signed(&[]) && !self_signed(&alone[..alone.len() / 2]),
        "an unreadable list is not"
    );
}

#[test]
fn the_subject_is_the_name_after_the_validity() {
    use crate::cert_issuer::cert_issuer;
    use crate::cert_subject::cert_subject;
    let subject = cert_subject(EXAMPLE_LEAF).expect("a subject");
    assert_ne!(Some(subject), cert_issuer(EXAMPLE_LEAF), "the leaf was issued by the CA");
    assert_eq!(Some(subject), cert_issuer(EXAMPLE_LEAF).and(cert_subject(EXAMPLE_LEAF)));
    assert_eq!(
        cert_subject(EXAMPLE_CA).map(|s| s.to_vec()),
        cert_issuer(EXAMPLE_LEAF).map(|s| s.to_vec()),
        "the CA's subject names the leaf's issuer"
    );
    assert!(cert_subject(&EXAMPLE_LEAF[..30]).is_none());
}

#[path = "cert_problem_roots.rs"]
mod roots;
