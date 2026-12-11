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

//! The certificate reader on damaged input: every prefix is refused, no
//! changed byte panics, and the DER rules hold.

use crate::snp_vectors::*;
use nsh_cvm::der::{unsigned, Der};
use nsh_cvm::x509::parse;

#[test]
fn every_proper_prefix_of_a_certificate_is_refused() {
    for cert in [MILAN_A_VCEK, TURIN_VCEK, nsh_cvm::snp::Product::Genoa.ask()] {
        assert!(parse(cert).is_some());
        for n in 0..cert.len() {
            assert!(parse(&cert[..n]).is_none(), "prefix {n}");
        }
    }
}

#[test]
fn no_changed_byte_panics_the_reader() {
    let mut c = MILAN_A_VCEK.to_vec();
    for at in 0..c.len() {
        for v in [0x00, 0x7f, 0x80, 0x81, 0xff] {
            let was = c[at];
            c[at] = v;
            let _ = parse(&c);
            c[at] = was;
        }
    }
}

#[test]
fn lengths_must_be_shortest_and_definite() {
    // A long form for a short length, an indefinite length, a leading zero
    // length byte, five length bytes, and a high tag number.
    for bad in [
        &[0x04, 0x81, 0x01, 0x00][..],
        &[0x30, 0x80, 0x00, 0x00],
        &[0x04, 0x82, 0x00, 0x81],
        &[0x04, 0x85, 0, 0, 0, 0, 1, 0],
        &[0x1f, 0x01, 0x00],
        &[0x04, 0x02, 0x00],
    ] {
        assert!(Der::new(bad).any().is_none(), "{bad:02x?}");
    }
    assert!(Der::new(&[0x04, 0x01, 0x00]).any().is_some());
}

#[test]
fn negative_integers_are_not_magnitudes() {
    assert_eq!(unsigned(&[0x00, 0x80]), Some(&[0x80][..]));
    assert_eq!(unsigned(&[0x00]), Some(&[0x00][..]));
    assert_eq!(unsigned(&[0x80]), None);
    assert_eq!(unsigned(&[]), None);
}
