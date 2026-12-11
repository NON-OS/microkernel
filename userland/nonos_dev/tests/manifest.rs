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

//! An app manifest read into capability bits, and every way one is
//! refused, each with its line.

use nonos_dev::{bits_of, parse, word_of, Language, Refused, Why, WORDS};

const NOTES: &str = "# app.manifest\nname: notes\nlanguage: rust\n\
needs: run, keep its own files\nmay ask for: use the network, show a window\n";

#[test]
fn a_manifest_reads_into_needed_and_asked_bits() {
    let m = parse(NOTES.as_bytes()).unwrap();
    assert_eq!((m.name.as_str(), m.language), ("notes", Language::Rust));
    assert_eq!(m.required, 0x11 | 0x40, "run is exec and memory; files is FileSystem");
    assert_eq!(m.optional, 0x4 | 0x7800, "network, and the four graphics bits");
    let bare = "name: tool\nlanguage: python\nneeds: run\n";
    assert_eq!(parse(bare.as_bytes()).unwrap().optional, 0, "nothing to ask for");
}

#[test]
fn every_phrase_is_its_own_bits_and_reads_back() {
    let mut all = 0u64;
    for (w, b) in WORDS {
        assert_eq!(bits_of(w), Some(*b));
        assert_eq!(word_of(*b), Some(*w));
        assert_eq!(all & b, 0, "{w} overlaps another phrase");
        all |= b;
    }
    assert_eq!(bits_of("use the internet"), None);
}

fn why(text: &str) -> Refused {
    parse(text.as_bytes()).unwrap_err()
}

#[test]
fn each_refusal_names_its_line() {
    let base = "name: a\nlanguage: c\nneeds: run\n";
    let cases = [
        (concat!("name: a\nlanguage: c\nneeds: run\n", "colour: red\n"), Why::UnknownKey, 4),
        ("name: a\nname: b\nlanguage: c\nneeds: run\n", Why::Twice, 2),
        ("name: A\nlanguage: c\nneeds: run\n", Why::BadName, 1),
        ("name: -a\nlanguage: c\nneeds: run\n", Why::BadName, 1),
        ("name: a\nlanguage: java\nneeds: run\n", Why::UnknownLanguage, 2),
        ("name: a\nlanguage: c\nneeds: run, fly\n", Why::UnknownWords, 3),
        ("name: a\nlanguage: c\nneeds: run, run\n", Why::Repeated, 3),
        ("name: a\nlanguage: c\nneeds run\n", Why::NotAField, 3),
    ];
    assert!(parse(base.as_bytes()).is_ok());
    for (text, want, line) in cases {
        assert_eq!(why(text), Refused { why: want, line }, "{text:?}");
    }
}

#[test]
fn the_whole_file_is_refused_for_what_it_lacks() {
    let whole = |why| Refused { why, line: 0 };
    assert_eq!(why("language: c\nneeds: run\n"), whole(Why::Missing));
    assert_eq!(why("name: a\nlanguage: c\nneeds: keep its own files\n"), whole(Why::Missing));
    assert_eq!(
        why("name: a\nlanguage: c\nneeds: run, use the network\nmay ask for: use the network\n"),
        whole(Why::Repeated)
    );
    assert_eq!(parse(&[0xff, 0xfe]), Err(whole(Why::TooLarge)));
    assert_eq!(parse(&vec![b'#'; 4097]), Err(whole(Why::TooLarge)));
    assert_eq!(
        why(&format!("name: {}\nlanguage: c\nneeds: run\n", "a".repeat(33))),
        Refused { why: Why::BadName, line: 1 }
    );
}
