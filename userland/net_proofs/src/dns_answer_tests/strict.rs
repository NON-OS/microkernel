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

//! What a response must be before any record in it is an answer: a
//! response, not a query; of class IN; and an alias followed only as the
//! first one listed and only as far as its own record holds it.

use super::{answer_v4, name, record, response, A, CNAME, QNAME};
use crate::dns::first_address;

#[test]
fn a_query_is_never_read_as_an_answer() {
    let mut m = response("example.org", A, 1);
    record(&mut m, &QNAME, A, 60, &[192, 0, 2, 1]);
    assert_eq!(answer_v4(&m), Some([192, 0, 2, 1]), "as a response it answers");
    m[2] &= 0x7F;
    assert!(first_address(&m).is_err(), "with QR clear it is a query");
}

#[test]
fn a_record_of_another_class_never_answers() {
    let mut m = response("example.org", A, 1);
    record(&mut m, &QNAME, A, 60, &[192, 0, 2, 1]);
    let class = m.len() - 4 - 2 - 4 - 2;
    m[class..class + 2].copy_from_slice(&3u16.to_be_bytes());
    assert_eq!(answer_v4(&m), None, "a CHAOS record is no address");
}

#[test]
fn the_first_alias_of_a_name_is_the_one_followed() {
    let mut m = response("example.org", A, 4);
    record(&mut m, &QNAME, CNAME, 60, &name("one.example"));
    record(&mut m, &QNAME, CNAME, 60, &name("two.example"));
    record(&mut m, &name("one.example"), A, 60, &[192, 0, 2, 1]);
    record(&mut m, &name("two.example"), A, 60, &[192, 0, 2, 2]);
    assert_eq!(answer_v4(&m), Some([192, 0, 2, 1]));
}

#[test]
fn an_alias_that_runs_past_its_record_is_not_followed() {
    let mut m = response("example.org", A, 2);
    record(&mut m, &name("evil.example"), A, 60, &[192, 0, 2, 66]);
    let target = name("evil.example");
    record(&mut m, &QNAME, CNAME, 60, &target[..2]);
    m.extend_from_slice(&target[2..]);
    assert_eq!(answer_v4(&m), None, "the target ends outside the CNAME record");
}
