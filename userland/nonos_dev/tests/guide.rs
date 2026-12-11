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
//! docs/using/build-an-app.md held to the code: its phrase table names every
//! phrase a manifest may use and no other, and the phrases it says a local
//! build can bind are exactly those inside the local ceiling.

use nonos_dev::{bits_of, LOCAL_CEILING, WORDS};

const GUIDE: &str = include_str!("../../../docs/using/build-an-app.md");

fn backticked(line: &str) -> Vec<&str> {
    line.split('`').skip(1).step_by(2).collect()
}

#[test]
fn the_phrase_table_is_the_manifests_words() {
    let start = GUIDE.find("| Phrase | What it allows |").expect("the phrase table");
    let rows: Vec<&str> = GUIDE[start..]
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .filter_map(|l| backticked(l).first().copied())
        .collect();
    let words: Vec<&str> = WORDS.iter().map(|(w, _)| *w).collect();
    assert_eq!(rows, words);
}

#[test]
fn the_local_phrases_are_the_local_ceiling() {
    let at =
        GUIDE.find("A build tagged by this machine alone binds at most").expect("the local line");
    let sentence = &GUIDE[at..at + GUIDE[at..].find("counting").expect("its end")];
    let joined = sentence.replace('\n', " ");
    let named = backticked(&joined);
    let mut said = 0;
    for phrase in &named {
        let bits = bits_of(phrase).expect("a manifest phrase");
        assert_eq!(bits & !LOCAL_CEILING, 0, "{phrase}");
        said |= bits;
    }
    let inside: Vec<&str> =
        WORDS.iter().filter(|(_, b)| b & !LOCAL_CEILING == 0).map(|(w, _)| *w).collect();
    assert_eq!(named, inside);
    assert_eq!(said, LOCAL_CEILING);
}
