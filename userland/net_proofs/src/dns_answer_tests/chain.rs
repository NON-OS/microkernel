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

//! The answer is a record of the type asked for, owned by the name asked for
//! or one its CNAME chain leads to, matched without case, at the least TTL.

use super::{answer_v4, name, record, response, A, AAAA, CNAME, QNAME};
use crate::dns::first_address;

/*
 * An address record for some other name is not the answer, wherever it sits
 * in the response. The first A or AAAA of any owner was taken.
 */
#[test]
fn an_address_for_another_name_is_not_the_answer() {
    let mut m = response("example.com", A, 1);
    record(&mut m, &name("evil.example"), A, 300, &[6, 6, 6, 6]);
    assert_eq!(answer_v4(&m), None);
}

#[test]
fn the_cname_chain_is_followed_past_a_decoy() {
    let mut m = response("www.example.com", A, 3);
    record(&mut m, &name("evil.example"), A, 300, &[6, 6, 6, 6]);
    record(&mut m, &QNAME, CNAME, 300, &name("cdn.example.net"));
    record(&mut m, &name("cdn.example.net"), A, 60, &[1, 2, 3, 4]);
    assert_eq!(answer_v4(&m), Some([1, 2, 3, 4]));
}

#[test]
fn a_chain_given_out_of_order_is_still_followed() {
    let mut m = response("a.example", A, 3);
    record(&mut m, &name("c.example"), A, 60, &[9, 9, 9, 9]);
    record(&mut m, &name("b.example"), CNAME, 60, &name("c.example"));
    record(&mut m, &QNAME, CNAME, 60, &name("b.example"));
    assert_eq!(answer_v4(&m), Some([9, 9, 9, 9]));
}

#[test]
fn a_cname_loop_ends_with_no_answer() {
    let mut m = response("a.example", A, 2);
    record(&mut m, &QNAME, CNAME, 60, &name("b.example"));
    record(&mut m, &name("b.example"), CNAME, 60, &name("a.example"));
    assert_eq!(answer_v4(&m), None);
}

/*
 * Asked for A, a response whose first record is the AAAA of the name still has
 * an A answer after it. The AAAA was returned, and the A lookup then failed.
 */
#[test]
fn only_the_type_asked_for_is_the_answer() {
    let mut m = response("example.com", A, 2);
    record(&mut m, &QNAME, AAAA, 60, &[0x20, 1, 0xd, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    record(&mut m, &QNAME, A, 60, &[192, 0, 2, 1]);
    assert_eq!(answer_v4(&m), Some([192, 0, 2, 1]));
}

#[test]
fn owner_names_match_without_case() {
    let mut m = response("Example.COM", A, 1);
    record(&mut m, &name("eXample.com"), A, 60, &[192, 0, 2, 7]);
    assert_eq!(answer_v4(&m), Some([192, 0, 2, 7]));
}

/// RFC 2181 8: a TTL with the top bit set is read as zero, and a chain is
/// only as fresh as its least fresh link.
#[test]
fn ttls_are_sane_and_the_chain_takes_the_least() {
    let mut m = response("example.com", A, 1);
    record(&mut m, &QNAME, A, 0x8000_0001, &[192, 0, 2, 1]);
    let Ok((_, a)) = first_address(&m) else { panic!("parses") };
    assert_eq!(a.expect("answer").ttl, 0);
    let mut c = response("www.example.com", A, 2);
    record(&mut c, &QNAME, CNAME, 30, &name("example.com"));
    record(&mut c, &name("example.com"), A, 3600, &[192, 0, 2, 1]);
    let Ok((_, a)) = first_address(&c) else { panic!("parses") };
    assert_eq!(a.expect("answer").ttl, 30);
}
