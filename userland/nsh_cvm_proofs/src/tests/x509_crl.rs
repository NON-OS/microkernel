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

//! The time and revocation list readers: times at their edges against
//! values computed by Python calendar.timegm, and every list cut, padded
//! or out of shape refused, and no changed byte panics the reader.

use crate::snp_vectors::CRLS;
use nsh_cvm::x509::parse_crl;
use nsh_cvm::x509::time::seconds;

#[test]
fn times_read_as_seconds_since_1970() {
    assert_eq!(seconds(b"700101000000Z", true), Some(0));
    assert_eq!(seconds(b"491231235959Z", true), Some(2_524_607_999));
    assert_eq!(seconds(b"20000229120000Z", false), Some(951_825_600));
    assert_eq!(seconds(b"20261209000000Z", false), Some(1_796_774_400));
    assert_eq!(seconds(b"261209000000Z", true), Some(1_796_774_400));
}

#[test]
fn times_out_of_shape_or_before_1970_are_refused() {
    for (t, utc) in [
        (&b"20010229000000Z"[..], false),
        (b"20261301000000Z", false),
        (b"20261200000000Z", false),
        (b"20261209240000Z", false),
        (b"20261209006000Z", false),
        (b"20261209000060Z", false),
        (b"20261209000000", false),
        (b"20261209000000.5Z", false),
        (b"2026120900000+Z", false),
        (b"500101000000Z", true),
        (b"19691231235959Z", false),
        (b"261209000000Z", false),
        (b"20261209000000Z", true),
    ] {
        assert_eq!(seconds(t, utc), None, "{}", String::from_utf8_lossy(t));
    }
}

#[test]
fn the_amd_lists_read_with_their_dates() {
    for der in CRLS {
        let l = parse_crl(der).expect("an AMD list reads");
        assert_eq!(l.next_update, 1_799_456_400);
        assert!(l.this_update < l.next_update && !l.revokes(&[0x01]));
    }
}

#[test]
fn a_list_cut_padded_or_of_another_version_is_refused() {
    let good = CRLS[0];
    for n in 0..good.len() {
        assert!(parse_crl(&good[..n]).is_none(), "cut at {n}");
    }
    assert!(parse_crl(&[good, &[0]].concat()).is_none());
    let tbs_version = good.windows(3).position(|w| w == [0x02, 0x01, 0x01]).expect("version 2");
    let mut v1 = good.to_vec();
    v1[tbs_version + 2] = 0;
    assert!(parse_crl(&v1).is_none());
}

#[test]
fn no_changed_byte_of_a_list_with_an_entry_panics_the_reader() {
    let mut c = include_bytes!("../../vectors/snp/crl/test/revokes-ask.crl").to_vec();
    assert!(parse_crl(&c).is_some_and(|l| l.revokes(&[0x0a, 0x5c])));
    for at in 0..c.len() {
        for v in [0x00, 0x7f, 0x80, 0x81, 0xff] {
            let was = c[at];
            c[at] = v;
            if let Some(l) = parse_crl(&c) {
                let _ = (l.revokes(&[0x0a, 0x5c]), l.current(1_796_774_400));
            }
            c[at] = was;
        }
    }
}
