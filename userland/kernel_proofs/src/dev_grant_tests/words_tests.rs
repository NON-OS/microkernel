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

//! the phrase table of nonos_dev (userland/nonos_dev/src/words.rs) read both
//! ways: every phrase a manifest may use names its bits, those bits name
//! the phrase back, a phrase the table lacks names nothing, and no two
//! phrases stand for the same bits or share one.

use super::words::{bits_of, word_of, WORDS};

#[test]
fn every_phrase_reads_both_ways() {
    for (phrase, bits) in WORDS {
        assert_eq!(bits_of(phrase), Some(*bits), "{phrase}");
        assert_eq!(word_of(*bits), Some(*phrase), "{bits:#x}");
    }
}

#[test]
fn a_phrase_or_bits_the_table_lacks_name_nothing() {
    assert_eq!(bits_of("do anything"), None);
    assert_eq!(bits_of("Run"), None, "phrases match exactly");
    assert_eq!(word_of(0), None);
    assert_eq!(word_of(1 << 0), None, "half of \"run\" is no phrase");
}

#[test]
fn no_two_phrases_overlap() {
    for (i, (a, x)) in WORDS.iter().enumerate() {
        assert_ne!(*x, 0, "{a}");
        for (b, y) in &WORDS[i + 1..] {
            assert_eq!(x & y, 0, "{a} and {b} share bits");
        }
    }
}
