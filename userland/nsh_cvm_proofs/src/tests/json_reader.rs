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

//! The strict JSON reader under TCB Info: what it reads, and every form it
//! refuses rather than guess at.

use crate::tdx_vectors::TCB_V4;
use nsh_cvm::json::{parse, MAX_DEPTH, MAX_DOC};

#[test]
fn values_and_their_exact_bytes() {
    let n = parse(b" {\"a\" : [1, true, null, \"x\"], \"b\":{\"c\":0}} ").unwrap();
    assert_eq!(n.get(b"a").unwrap().raw, b"[1, true, null, \"x\"]");
    assert_eq!(n.get(b"b").unwrap().raw, b"{\"c\":0}");
    assert_eq!(n.get(b"a").unwrap().items().unwrap()[0].int(), Some(1));
    assert_eq!(n.get(b"a").unwrap().items().unwrap()[3].str(), Some(b"x".as_slice()));
    assert_eq!(n.get(b"b").unwrap().get(b"c").unwrap().int(), Some(0));
    assert!(n.get(b"z").is_none());
    assert_eq!(parse(b"18446744073709551615").unwrap().int(), Some(u64::MAX));
}

#[test]
fn refused_forms() {
    for bad in [
        &b""[..],
        b"{\"a\":1,\"a\":2}",
        b"\"a\\\"b\"",
        b"\"\\u0041\"",
        b"01",
        b"1.5",
        b"-1",
        b"1e3",
        b"18446744073709551616",
        b"{\"a\":1,}",
        b"[1,]",
        b"{a:1}",
        b"{\"a\" 1}",
        b"[1] [2]",
        b"tru",
        b"\"open",
    ] {
        assert!(parse(bad).is_none(), "{:?} read", core::str::from_utf8(bad));
    }
}

#[test]
fn depth_and_size_are_bounded() {
    let nest = |d: usize| [vec![b'['; d], vec![b']'; d]].concat();
    assert!(parse(&nest(MAX_DEPTH)).is_some());
    assert!(parse(&nest(MAX_DEPTH + 1)).is_none());
    let pad = |n: usize| [vec![b' '; n - 1], vec![b'0']].concat();
    assert!(parse(&pad(MAX_DOC)).is_some());
    assert!(parse(&pad(MAX_DOC + 1)).is_none());
}

#[test]
fn every_cut_of_the_recorded_tcb_info_is_refused() {
    assert!(parse(TCB_V4).is_some());
    for end in 0..TCB_V4.len() {
        assert!(parse(&TCB_V4[..end]).is_none(), "cut at {end} read");
    }
}
