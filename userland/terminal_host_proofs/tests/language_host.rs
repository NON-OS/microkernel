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

//! The words of the languages: each is the program of a toolchain listing
//! the market carries (nonos-data/market/images), given to the Linux
//! personality as `linux PROGRAM ARGS`, and a word whose listing is not in
//! yet says it installs from the install medium and what that costs on a
//! live start.

extern crate alloc;

#[path = "../../capsule_terminal/src/command/builtin/language.rs"]
mod language;

use language::{argv, installing, of, WORDS};

const IMAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/market/images");

fn listings() -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(IMAGES).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let at = text.find("\"listing_id\": \"").unwrap() + 15;
        out.push(text[at..at + text[at..].find('"').unwrap()].to_string());
    }
    out
}

#[test]
fn every_word_is_the_program_of_a_listing_the_market_carries() {
    let carried = listings();
    for (word, listing, _) in WORDS {
        let listing = std::str::from_utf8(listing).unwrap();
        assert!(
            carried.iter().any(|l| l == listing),
            "{}: {listing} is no entry",
            String::from_utf8_lossy(word)
        );
    }
}

#[test]
fn the_words_a_person_types_reach_their_programs() {
    assert_eq!(of(b"cc"), Some((&b"linux.nonos-image-gcc"[..], &b"cc"[..])));
    assert_eq!(of(b"make"), Some((&b"linux.nonos-image-gcc"[..], &b"make"[..])));
    assert_eq!(of(b"cargo"), Some((&b"linux.nonos-image-rust"[..], &b"cargo"[..])));
    assert_eq!(of(b"npm"), Some((&b"linux.nonos-image-nodejs"[..], &b"npm"[..])));
    assert_eq!(of(b"python"), Some((&b"linux.nonos-image-python3"[..], &b"python3"[..])));
    assert_eq!(of(b"cpython"), None);
    assert_eq!(of(b"Go"), None);
    for word in ["cc", "gcc", "clang", "make", "cargo", "rustc", "go", "node", "npm", "python"] {
        assert!(of(word.as_bytes()).is_some(), "{word}");
    }
}

#[test]
fn the_personality_is_given_linux_the_program_and_the_rest() {
    let rest: [&[u8]; 3] = [b"build", b"-o", b"hello"];
    assert_eq!(argv(b"go", &rest), vec![&b"linux"[..], b"go", b"build", b"-o", b"hello"]);
    assert_eq!(argv(b"python3", &[]), vec![&b"linux"[..], b"python3"]);
}

#[test]
fn a_word_not_installed_says_where_it_comes_from_and_its_cost() {
    let line = String::from_utf8(installing(b"cargo", b"linux.nonos-image-rust")).unwrap();
    assert!(
        line.starts_with(
            "cargo: installing linux.nonos-image-rust from this machine's install medium"
        ),
        "{line}"
    );
    assert!(line.contains("live start") && line.contains("memory until power off"), "{line}");
    assert!(line.ends_with("Type it again once it says installed"), "{line}");
}
