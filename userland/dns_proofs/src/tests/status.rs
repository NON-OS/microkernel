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

//! What status ends a failed lookup: the exchange's own, not one for all.

use crate::protocol::{E_BAD_ANSWER, E_NXDOMAIN, E_SERVFAIL, E_TIMEOUT};
use crate::upstream::{fresh, queries, resolve_a, script, Datagram};

/*
 * Each way a lookup can fail reaches the caller as itself. They all used to
 * come back as SERVFAIL, so a runtime could not tell a name that does not
 * exist (not worth retrying) from a server that did not answer (worth it).
 */
#[test]
fn silence_ends_in_timeout_after_the_deadline() {
    let _g = fresh();
    script(|_| Vec::new());
    assert_eq!(resolve_a("example.com"), (E_TIMEOUT, None));
    assert!(queries() >= 2, "the query was sent again while waiting");
}

fn with_rcode(q: &[u8], rcode: u8) -> Vec<u8> {
    let mut m = q.to_vec();
    m[2] = 0x81;
    m[3] = 0x80 | rcode;
    m
}

#[test]
fn a_name_that_does_not_exist_is_nxdomain() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(with_rcode(&q.bytes, 3))]);
    assert_eq!(resolve_a("nowhere.example"), (E_NXDOMAIN, None));
}

#[test]
fn a_server_failure_is_servfail() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(with_rcode(&q.bytes, 2))]);
    assert_eq!(resolve_a("example.com"), (E_SERVFAIL, None));
}

#[test]
fn a_name_with_no_address_of_the_type_is_nxdomain() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(with_rcode(&q.bytes, 0))]);
    assert_eq!(resolve_a("example.com"), (E_NXDOMAIN, None));
}

/* A reply to this query, its id and question matched, that says it holds
 * an answer and holds none: it fails its check, and says so, not as the
 * server refusing the name, nor as a name that does not exist. */
#[test]
fn an_answer_that_fails_its_check_is_said_as_that() {
    let _g = fresh();
    script(|q| {
        let mut m = with_rcode(&q.bytes, 0);
        m[7] = 1;
        vec![Datagram::from_server(m)]
    });
    assert_eq!(resolve_a("example.com"), (E_BAD_ANSWER, None));
    assert_ne!(E_BAD_ANSWER, E_SERVFAIL);
}
