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

//! Opening `nsh-client-policy/1`: a good file opens with its hosts, and
//! each check refuses with its own error, in the documented order.

use nsh_attest::policy::file::{open, Addr, FileError};
use nsh_attest::PolicyError;

use crate::build::policy_file::{anchor, host, File};

#[test]
fn a_good_file_opens_with_its_hosts() {
    let o = open(&File::good().signed(), &anchor(), 9).expect("a good file opens");
    assert_eq!((o.serial, o.issued_ms, o.hosts.len()), (9, 1_765_000_000_000, 2));
    let b = o.host("b.fleet").expect("b.fleet is named");
    assert_eq!((b.port, b.addrs.as_slice()), (22, &[Addr::V4([10, 0, 0, 2])][..]));
    assert!(o.host("c.fleet").is_none());
}

#[test]
fn a_file_signed_by_another_key_is_refused_at_the_anchor() {
    let f = File { signer: crate::build::keys::STRANGER, ..File::good() };
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Anchor));
}

#[test]
fn a_change_to_either_signature_half_or_the_body_is_refused() {
    let good = File::good().signed();
    let body = File::good().body().len();
    let signer = body - 32 - 1952;
    let sig = |at: usize| (at, FileError::Signature);
    let cases = [sig(16), sig(signer - 1), sig(body), sig(body + 63), sig(body + 64)];
    let cases = cases.into_iter().chain([sig(good.len() - 1), (signer, FileError::Anchor)]);
    for (at, want) in cases.chain([(body - 1, FileError::Anchor)]) {
        let mut f = good.clone();
        f[at] ^= 1;
        assert_eq!(open(&f, &anchor(), 0).err(), Some(want), "byte {at}");
    }
}

#[test]
fn a_serial_below_the_highest_opened_is_refused() {
    let f = File::good().signed();
    assert_eq!(open(&f, &anchor(), 10).err(), Some(FileError::Rollback));
    assert!(open(&f, &anchor(), 9).is_ok());
}

#[test]
fn every_list_out_of_order_or_repeated_is_refused() {
    let mut f = File::good();
    f.authorities.reverse();
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Order));
    let f = File { revoked: vec![[2; 64], [1; 64]], ..File::good() };
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Order));
    let f = File { revoked: vec![[1; 64], [1; 64]], ..File::good() };
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Order));
    let f = File { hosts: vec![host("b.fleet", 2), host("a.fleet", 1)], ..File::good() };
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Order));
    let f = File { hosts: vec![host("a.fleet", 1), host("a.fleet", 2)], ..File::good() };
    assert_eq!(open(&f.signed(), &anchor(), 0).err(), Some(FileError::Order));
}

#[test]
fn a_signed_policy_that_breaks_a_policy_rule_is_refused() {
    let f = File { fleet_id: [0; 16], ..File::good() };
    let e = open(&f.signed(), &anchor(), 0).err();
    assert_eq!(e, Some(FileError::Policy(PolicyError::Fleet)));
    let mut f = File::good();
    f.releases[0].pcr8 = [0; 32];
    let e = open(&f.signed(), &anchor(), 0).err();
    assert_eq!(e, Some(FileError::Policy(PolicyError::ZeroValue)));
}

#[test]
fn a_file_with_no_hosts_opens_and_names_none() {
    let f = File { hosts: vec![], ..File::good() };
    let o = open(&f.signed(), &anchor(), 0).expect("hosts may be empty");
    assert!(o.hosts.is_empty() && o.host("a.fleet").is_none());
}
