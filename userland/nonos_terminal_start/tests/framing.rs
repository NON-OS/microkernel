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
//! The store request and the Terminal answer, and the names the store may
//! ask for.

use nonos_terminal_start::{
    answer, parse_reply, parse_request, request, valid, Reply, Status, NAME_MAX, OP_START,
};

#[test]
fn a_request_reads_back_whole() {
    let r = request(7, b"hello-2").unwrap();
    assert_eq!(parse_request(&r), Some((7, &b"hello-2"[..])));
    assert_eq!(u16::from_le_bytes([r[4], r[5]]), OP_START);
}

#[test]
fn a_cut_padded_or_foreign_request_is_no_request() {
    let r = request(7, b"hello").unwrap();
    assert_eq!(parse_request(&r[..r.len() - 1]), None);
    let mut more = r.clone();
    more.push(b'x');
    assert_eq!(parse_request(&more), None);
    let mut other = r.clone();
    other[4] = 9;
    assert_eq!(parse_request(&other), None);
    let mut flagged = r.clone();
    flagged[6] = 1;
    assert_eq!(parse_request(&flagged), None);
    assert_eq!(parse_request(&[]), None);
}

#[test]
fn only_a_folder_name_is_asked_for() {
    for bad in [&b""[..], b"..", b"a/b", b"/abs", b"A", b"a b", b"a.b", b"\x00"] {
        assert!(!valid(bad), "{bad:?}");
        assert_eq!(request(1, bad), None, "{bad:?}");
    }
    assert!(valid(&[b'a'; NAME_MAX]) && !valid(&[b'a'; NAME_MAX + 1]));
    let mut forged = request(1, b"ab").unwrap();
    let at = forged.len() - 2;
    forged[at..].copy_from_slice(b"./");
    assert_eq!(parse_request(&forged), None, "a request carrying a path is refused");
}

#[test]
fn an_answer_reads_back_for_its_request_only() {
    for s in [Status::Started, Status::NotInstalled, Status::Busy, Status::Invalid] {
        assert_eq!(parse_reply(&answer(3, s), 3), Some(Reply::Started(s as i32)));
        assert_eq!(parse_reply(&answer(3, s), 4), None);
    }
    assert_eq!(parse_reply(&answer(3, Status::Started)[..11], 3), None);
    assert_eq!(parse_reply(&request(3, b"a").unwrap(), 3), None);
}

#[test]
fn the_name_rule_is_the_manifest_rule() {
    assert_eq!(NAME_MAX, nonos_dev::NAME_MAX);
    let manifest = |n: &str| {
        nonos_dev::parse(format!("name: {n}\nlanguage: rust\nneeds: run\n").as_bytes()).is_ok()
    };
    for n in ["a", "app-2", "x".repeat(NAME_MAX).as_str(), "A", "a_b", "a.b", "", "a/b"] {
        assert_eq!(valid(n.as_bytes()), manifest(n), "{n:?}");
    }
}
