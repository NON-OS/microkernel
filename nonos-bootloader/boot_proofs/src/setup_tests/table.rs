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

//! The table is whole: each choice once, as many words as the record has
//! values, and for each value a line that says what it does.

use crate::handoff::types::setup::{CHOICES, DEFAULTS, LIMITS};
use crate::setup::table::*;

fn lines() -> impl Iterator<Item = &'static Line> {
    SECTIONS.iter().flat_map(|s| s.lines)
}

#[test]
fn every_choice_of_the_record_has_one_line_with_a_word_for_each_value() {
    for slot in 0..SLOTS {
        let found: Vec<_> = lines().filter(|l| l.kind == Kind::Choice(slot)).collect();
        let limit = LIMITS.get(slot).filter(|_| slot < CHOICES).map_or(2, |&l| l as usize);
        if limit == 1 {
            assert!(found.is_empty(), "slot {slot} has no meaning yet");
            continue;
        }
        assert_eq!(found.len(), 1, "slot {slot}");
        assert_eq!(found[0].values.len(), limit, "{}", found[0].key);
        if slot < CHOICES {
            assert_eq!(found[0].default, DEFAULTS.get(slot));
        }
    }
}

#[test]
fn every_fact_has_one_line_and_no_values() {
    let facts: Vec<_> = lines().filter(|l| matches!(l.kind, Kind::Fact(_))).collect();
    assert_eq!(facts.len(), FACTS);
    for (i, l) in facts.iter().enumerate() {
        assert!(l.values.is_empty());
        assert!(facts[..i].iter().all(|o| o.kind != l.kind), "{} twice", l.key);
    }
}

#[test]
fn keys_are_distinct_and_the_words_fit_a_line() {
    let all: Vec<_> = lines().collect();
    for (i, l) in all.iter().enumerate() {
        assert!(all[..i].iter().all(|o| o.key != l.key), "{} twice", l.key);
        assert!(!l.label.is_empty() && l.label.len() <= 30, "{}", l.key);
        let fits = |s: &[u8]| !s.is_empty() && s.len() <= 92;
        assert_eq!(fits(l.help), l.values.is_empty(), "{} help {}", l.key, l.help.len());
        for (word, means) in l.values {
            assert!(!word.is_empty() && word.len() <= 32 && fits(means), "{}", l.key);
        }
    }
}

/// "Off: ..." under a row that says On reads as a contradiction.
#[test]
fn every_value_has_a_line_of_its_own_that_names_no_other() {
    for l in lines() {
        for (i, (word, means)) in l.values.iter().enumerate() {
            assert!(means.ends_with(b"."), "{} {i}", l.key);
            for (other, (theirs, said)) in l.values.iter().enumerate() {
                assert!(i == other || means != said, "{}: {i} and {other} say the same", l.key);
                let names = means.starts_with(&[theirs, &b":"[..]].concat());
                assert!(!names, "{}: {:?} speaks of another", l.key, word);
            }
        }
    }
}

#[test]
fn waits_and_modes_match_the_words() {
    let line = |slot| line_of(slot).unwrap();
    for (s, word) in WAITS_S.iter().zip(line(crate::handoff::types::setup::WAIT).values) {
        assert_eq!(&format!("{s} s").into_bytes(), word.0);
        assert!(String::from_utf8_lossy(word.1).contains(&format!(" {s} seconds ")));
    }
    for ((w, h), word) in MODES.iter().zip(line(crate::handoff::types::setup::MODE).values).skip(1)
    {
        let said: String = word.0.iter().map(|&b| b as char).collect();
        assert_eq!(said, format!("{w} \u{D7} {h}"));
    }
}
