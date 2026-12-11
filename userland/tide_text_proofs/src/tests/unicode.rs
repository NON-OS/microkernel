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
//! The class tables: ordered and disjoint, letters and numbers apart, and
//! whitespace exactly the White_Space of Unicode, which the char of Rust also holds.

use tide_text::{is_letter, is_number, is_space};

#[test]
fn classes() {
    for c in ['a', 'Z', 'é', 'ß', 'Ω', 'Ж', '日', 'ㄱ', 'ǅ'] {
        assert!(is_letter(c) && !is_number(c) && !is_space(c), "{c}");
    }
    for c in ['0', '9', '²', '½', 'Ⅻ', '٣', '𝟘'] {
        assert!(is_number(c) && !is_letter(c), "{c}");
    }
    // Marks, punctuation and symbols are neither.
    for c in ['\u{301}', '\u{94d}', '.', '-', '€', '\u{1f44d}', '\u{200b}'] {
        assert!(!is_letter(c) && !is_number(c) && !is_space(c), "{c:?}");
    }
    for c in (0..=0x10FFFFu32).filter_map(char::from_u32) {
        assert_eq!(is_space(c), c.is_whitespace(), "{c:?}");
        assert!(!(is_letter(c) && is_number(c)), "{c:?}");
    }
}
