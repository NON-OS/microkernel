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

//! The recipe file on the host: what build writes, publish reads back to
//! the same digest, at the path both name; and a file that is not exactly
//! that, a sign, a capital or a digit short among them, reads as nothing.

use nonos_dev::{layout, recipe_of, recipe_text};

#[test]
fn what_build_writes_publish_reads_back() {
    for seed in 0u8..=255 {
        let digest: [u8; 32] =
            core::array::from_fn(|i| seed.wrapping_mul(31).wrapping_add(i as u8 * 7));
        let text = recipe_text(&digest);
        assert_eq!(text.len(), 64);
        assert_eq!(recipe_of(text.as_bytes()), Some(digest));
        assert_eq!(recipe_of(format!("{text}\n").as_bytes()), Some(digest));
    }
    assert_eq!(layout::recipe("hello"), "out/hello.recipe");
}

#[test]
fn a_file_changed_by_hand_reads_as_nothing() {
    let text = recipe_text(&[0xab; 32]);
    let signed = format!("+a{}", &text[2..]);
    let capital = text.to_uppercase();
    let short = &text[..63];
    let long = format!("{text}0");
    let spaced = format!(" {}", &text[1..]);
    for bad in [signed.as_str(), &capital, short, &long, &spaced, "", "\n", &format!("{text}\n\n")]
    {
        assert_eq!(recipe_of(bad.as_bytes()), None, "{bad:?}");
    }
}
