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
//! live start, then runs the line by itself once it is in, if the prompt is
//! still empty, and else says it is ready.

extern crate alloc;

#[path = "../../capsule_terminal/src/command/builtin/language.rs"]
mod language;

use language::{argv, dropped, ended, image, installing, next, of, said, Next, Waiting, WORDS};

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
fn the_personality_is_given_the_image_the_program_and_the_rest() {
    let rest: [&[u8]; 3] = [b"build", b"-o", b"hello"];
    assert_eq!(
        argv(b"linux.nonos-image-go", b"go", &rest),
        vec![&b"linux"[..], b"--in", b"go", b"go", b"build", b"-o", b"hello"]
    );
    assert_eq!(
        argv(b"linux.nonos-image-gcc", b"make", &[]),
        vec![&b"linux"[..], b"--in", b"gcc", b"make"]
    );
    for (_, listing, program) in WORDS {
        let words = argv(listing, program, &[]);
        assert_eq!(words[2], image(listing), "{:?}", String::from_utf8_lossy(program));
        assert!(!words[2].starts_with(b"linux."), "an image word, not a listing");
    }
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
    assert!(line.ends_with("The line runs once it is installed; Ctrl+C stops the wait"), "{line}");
}

fn cargo_waiting() -> Waiting {
    Waiting {
        word: b"cargo".to_vec(),
        listing: b"linux.nonos-image-rust".to_vec(),
        line: b"cargo build --offline".to_vec(),
        due: 0,
    }
}

#[test]
fn the_line_runs_by_itself_once_installed_if_the_prompt_is_empty() {
    // (installed, pending, busy, typing)
    assert_eq!(next(false, true, false, false), Next::Wait, "still installing");
    assert_eq!(next(true, false, false, false), Next::Run);
    assert_eq!(next(true, false, true, false), Next::Wait, "a program has the prompt");
    assert_eq!(next(true, false, false, true), Next::Ready, "something is typed there");
    assert_eq!(next(false, false, false, false), Next::Gone, "the install ended without it");
    assert_eq!(next(false, false, true, true), Next::Gone);
}

#[test]
fn what_is_said_when_the_line_does_not_run() {
    let w = cargo_waiting();
    assert_eq!(
        (w.line.as_slice(), w.due),
        (&b"cargo build --offline"[..], 0),
        "what runs, and when"
    );
    let line = |n| said(&w, n).map(|b| String::from_utf8(b).unwrap());
    assert_eq!(
        line(Next::Ready).unwrap(),
        "cargo: linux.nonos-image-rust is installed; the line waits in history: Up and Enter run it"
    );
    assert_eq!(
        line(Next::Gone).unwrap(),
        "cargo: linux.nonos-image-rust did not install, so the line did not run"
    );
    assert_eq!(line(Next::Run), None);
    assert_eq!(line(Next::Wait), None);
    assert_eq!(
        String::from_utf8(dropped(&w)).unwrap(),
        "cargo: the line will not run; the install of linux.nonos-image-rust goes on"
    );
}

#[test]
fn a_language_job_ends_in_the_log_with_its_listing_program_and_status_only() {
    let line = String::from_utf8(ended(b"linux.nonos-image-rust", b"cargo", 0)).unwrap();
    assert_eq!(line, "[TERM-LANG] linux.nonos-image-rust: cargo ended with status 0\n");
    let line = String::from_utf8(ended(b"linux.nonos-image-gcc", b"make", 2)).unwrap();
    assert_eq!(line, "[TERM-LANG] linux.nonos-image-gcc: make ended with status 2\n");
}
