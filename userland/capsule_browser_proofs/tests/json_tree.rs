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
//! The JSON reader under `JSON.parse`, on its own: each kind of value, an
//! object's later key winning, what follows a value left unread, the
//! escapes JSON names with a surrogate pair joined, and the bounds on
//! depth, items and string length, past which nothing is read.

extern crate alloc;

#[path = "../../capsule_browser/src/browser/js/interp/natives/json_tree.rs"]
mod json_tree;

use json_tree::{parse, Json, MAX_DEPTH, MAX_ITEMS, MAX_STRING};

fn s(t: &str) -> Json {
    Json::Str(t.into())
}

#[test]
fn each_kind_of_value_reads() {
    assert_eq!(parse(b" null"), Some(Json::Null));
    assert_eq!(parse(b"true"), Some(Json::Bool(true)));
    assert_eq!(parse(b"false"), Some(Json::Bool(false)));
    assert_eq!(parse(b"-1.5e2"), Some(Json::Num(-150.0)));
    assert_eq!(parse(b"\"a\\nb\\t\\r\\u0041\""), Some(s("a\nb\t\rA")));
    assert_eq!(parse("\"é中\"".as_bytes()), Some(s("é中")));
    let got = parse(b"[1, {\"k\": [true, null]}, \"x\"]").unwrap();
    let Json::Array(items) = got else { panic!("an array") };
    assert_eq!(items.len(), 3);
    let Json::Object(m) = &items[1] else { panic!("an object") };
    assert_eq!(m["k"], Json::Array(vec![Json::Bool(true), Json::Null]));
}

#[test]
fn a_later_key_wins_and_what_follows_is_left() {
    let Some(Json::Object(m)) = parse(b"{\"a\":1,\"a\":2}") else { panic!() };
    assert_eq!((m.len(), &m["a"]), (1, &Json::Num(2.0)));
    assert_eq!(parse(b"1 trailing"), Some(Json::Num(1.0)));
}

#[test]
fn malformed_text_reads_as_nothing() {
    for bad in [
        "",
        "[1,",
        "[1 2]",
        "{\"a\" 1}",
        "{1:2}",
        "\"open",
        "nul",
        "1e999",
        "-",
        "\"\\u12\"",
        "\"\u{e9}",
    ] {
        assert_eq!(parse(bad.as_bytes()), None, "{bad:?}");
    }
    assert_eq!(parse(b"\"\xff\xfe\""), None, "bytes that are not UTF-8");
}

#[test]
fn past_the_bounds_nothing_is_read() {
    let deep = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
    assert!(parse(deep(MAX_DEPTH as usize + 1).as_bytes()).is_some(), "the deepest allowed");
    assert_eq!(parse(deep(MAX_DEPTH as usize + 2).as_bytes()), None, "one deeper");
    let list = |n: usize| format!("[{}]", vec!["0"; n].join(","));
    assert!(parse(list(MAX_ITEMS).as_bytes()).is_some());
    assert_eq!(parse(list(MAX_ITEMS + 1).as_bytes()), None);
    let text = |n: usize| format!("\"{}\"", "a".repeat(n));
    assert!(parse(text(MAX_STRING).as_bytes()).is_some());
    assert_eq!(parse(text(MAX_STRING + 1).as_bytes()), None);
}

#[test]
fn every_escape_json_names_reads_and_no_other() {
    let got = parse(br#""\b\f\/\\\"\n\r\t""#);
    assert_eq!(got, Some(s("\u{8}\u{c}/\\\"\n\r\t")));
    for bad in [r#""\x""#, r#""\u+041""#, r#""\u00g1""#, r#""\a""#] {
        assert_eq!(parse(bad.as_bytes()), None, "{bad}");
    }
}

#[test]
fn a_surrogate_pair_is_one_character_and_a_lone_half_is_a_replacement() {
    assert_eq!(parse(br#""\uD83D\uDE00""#), Some(s("\u{1F600}")));
    assert_eq!(parse(br#""\ud83d\ude00!""#), Some(s("\u{1F600}!")));
    assert_eq!(parse(br#""\uD83D""#), Some(s("\u{fffd}")));
    assert_eq!(parse(br#""\uDE00x""#), Some(s("\u{fffd}x")));
    assert_eq!(parse(br#""\uD83D\u0041""#), Some(s("\u{fffd}A")), "a high half before a letter");
    assert_eq!(parse(br#""\uD83D\uD83D\uDE00""#), Some(s("\u{fffd}\u{1F600}")));
    assert_eq!(parse(br#""\uDBFF\uDFFF""#), Some(s("\u{10FFFF}")), "the last pair");
    assert_eq!(parse(br#""\uD83D\uE000""#), Some(s("\u{fffd}\u{E000}")), "no low half after");
}
