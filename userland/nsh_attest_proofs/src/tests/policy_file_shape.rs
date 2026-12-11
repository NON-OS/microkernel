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

//! The shape of `nsh-client-policy/1`: every cut, every trailing byte and
//! every field outside its bounds is a `Format` refusal, read before any
//! signature is checked.

use nsh_attest::policy::file::{open, Addr, FileError, Host};
use nsh_attest::policy::{MAX_AUTHORITIES, MAX_NETWORK};

use crate::build::policy_file::{anchor, File};

fn format(f: &File) -> Option<FileError> {
    open(&f.signed(), &anchor(), 0).err()
}

#[test]
fn every_cut_and_a_trailing_byte_are_refused() {
    let good = File::good().signed();
    for n in (0..good.len()).step_by(97).chain([good.len() - 1]) {
        assert_eq!(open(&good[..n], &anchor(), 0).err(), Some(FileError::Format), "cut at {n}");
    }
    let long = [&good[..], &[0]].concat();
    assert_eq!(open(&long, &anchor(), 0).err(), Some(FileError::Format));
}

#[test]
fn another_magic_version_or_reserved_byte_is_refused() {
    for at in [0, 4, 6, 7] {
        let mut f = File::good().signed();
        f[at] ^= 1;
        assert_eq!(open(&f, &anchor(), 0).err(), Some(FileError::Format), "byte {at}");
    }
}

#[test]
fn counts_outside_their_bounds_are_refused() {
    assert_eq!(format(&File { authorities: vec![], ..File::good() }), Some(FileError::Format));
    let mut f = File::good();
    let a = f.authorities[0].clone();
    f.authorities = vec![a; MAX_AUTHORITIES + 1];
    assert_eq!(format(&f), Some(FileError::Format));
    assert_eq!(format(&File { releases: vec![], ..File::good() }), Some(FileError::Format));
    let mut f = File::good();
    f.releases[0].network = vec![[3; 32]; MAX_NETWORK + 1];
    assert_eq!(format(&f), Some(FileError::Format));
}

#[test]
fn a_host_outside_its_shape_is_refused() {
    let v4 = vec![Addr::V4([10, 0, 0, 1])];
    let bad = [
        Host { name: "A.fleet".into(), port: 22, addrs: v4.clone() },
        Host { name: "a..fleet".into(), port: 22, addrs: v4.clone() },
        Host { name: "a.fleet".into(), port: 0, addrs: v4.clone() },
        Host { name: "a.fleet".into(), port: 22, addrs: vec![] },
        Host { name: "a.fleet".into(), port: 22, addrs: vec![Addr::V6([1; 16]); 9] },
    ];
    for h in bad {
        let name = h.name.clone();
        let f = File { hosts: vec![h], ..File::good() };
        assert_eq!(format(&f), Some(FileError::Format), "host {name}");
    }
}

#[test]
fn an_address_family_other_than_4_or_6_is_refused() {
    let f = File::good();
    let mut b = f.signed();
    let at = f.body().len() - 1952 - 32 - 5;
    assert_eq!(b[at], 4);
    b[at] = 5;
    assert_eq!(open(&b, &anchor(), 0).err(), Some(FileError::Format));
}
