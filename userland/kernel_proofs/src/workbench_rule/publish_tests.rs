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

//! The publish ask rule (security/workbench/ask/publish.rs), run on the
//! host: the app names the strip shows verbatim, the digest prefix it shows,
//! and the binding of an answer to its digest and nonce.

use super::publish::{app_named, binds, digest_prefix, MAX_APP};

fn named(raw: &[u8]) -> Option<Vec<u8>> {
    let mut out = [0u8; MAX_APP];
    app_named(raw, &mut out).map(|n| out[..n].to_vec())
}

#[test]
fn printable_names_up_to_the_bound_show_as_given() {
    assert_eq!(named(b"Notes 2.1").unwrap(), b"Notes 2.1");
    assert_eq!(named(b"a").unwrap(), b"a");
    let full = [b'x'; MAX_APP];
    assert_eq!(named(&full).unwrap(), full);
    assert_eq!(named(b" ~!#$%&'()*+,-./:;<=>?@[]^_`{|}").unwrap().len(), 31);
}

#[test]
fn a_name_that_could_reword_the_line_is_refused() {
    assert_eq!(named(b""), None);
    assert_eq!(named(&[b'x'; MAX_APP + 1]), None);
    for bad in [&b"a\"b"[..], b"a\\b", b"a\nb", b"a\x1bb", b"a\x7fb", b"\xc3\xa9", b"\0"] {
        assert_eq!(named(bad), None, "{bad:?} taken");
    }
}

#[test]
fn the_prefix_is_the_first_eight_bytes_most_significant_first() {
    let mut d = [0u8; 32];
    for (i, b) in d.iter_mut().enumerate() {
        *b = i as u8 + 1;
    }
    assert_eq!(digest_prefix(&d), 0x0102_0304_0506_0708);
    d[8] = 0xff;
    assert_eq!(digest_prefix(&d), 0x0102_0304_0506_0708, "byte 8 is not shown");
}

#[test]
fn an_answer_binds_to_both_the_digest_and_the_nonce() {
    let (d, n) = ([7u8; 32], [9u8; 16]);
    assert!(binds(&d, &n, &d, &n));
    for i in 0..32 {
        let mut other = d;
        other[i] ^= 1;
        assert!(!binds(&d, &n, &other, &n), "digest byte {i} not bound");
    }
    for i in 0..16 {
        let mut other = n;
        other[i] ^= 1;
        assert!(!binds(&d, &n, &d, &other), "nonce byte {i} not bound");
    }
}
