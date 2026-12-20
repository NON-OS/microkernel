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

//! Any text as a media query list, from a link or style `media` attribute
//! or an @media prelude, judged at any viewport. It never panics and always
//! ends. An empty list matches and one holding a brace or a semicolon does
//! not. A width or height bound only turns on as the viewport grows past it
//! (min-) and only turns off (max-), in plain and range syntax, so a page
//! cannot be laid out for a size it is not shown at.

#![no_main]

use capsule_browser_proofs::browser::css::color::media_query_matches as matches;
use libfuzzer_sys::fuzz_target;

/// What the input may put inside one parenthesized feature.
fn bound(text: &str) -> String {
    text.chars().filter(|c| !"{}();,".contains(*c)).take(24).collect()
}

fn word(b: &[u8], at: usize) -> u32 {
    let mut w = [0u8; 4];
    w.iter_mut().zip(b.get(at..).unwrap_or_default()).for_each(|(d, s)| *d = *s);
    u32::from_le_bytes(w) % 20_000
}

fuzz_target!(|data: &[u8]| {
    let (w, h, step) = (word(data, 0), word(data, 4), 1 + word(data, 8) % 4_000);
    let text = String::from_utf8_lossy(data.get(12..).unwrap_or_default());
    let any = matches(&text, w, h);
    if text.trim().is_empty() {
        assert!(any, "an empty list that does not match");
    } else if text.contains(['{', '}', ';']) {
        assert!(!any, "a list with a brace or a semicolon that matches");
    }
    let v = bound(&text);
    for (min, max) in [("min-width", "max-width"), ("min-height", "max-height")] {
        let grow = |q: &str| {
            if min == "min-width" {
                (matches(q, w, h), matches(q, w + step, h))
            } else {
                (matches(q, w, h), matches(q, w, h + step))
            }
        };
        let (lo, hi) = grow(&format!("({min}: {v})"));
        assert!(!lo || hi, "{min} that turns off as the viewport grows");
        let (lo, hi) = grow(&format!("({max}: {v})"));
        assert!(lo || !hi, "{max} that turns on as the viewport grows");
        let axis = &min[4..];
        let (lo, hi) = grow(&format!("({axis} >= {v})"));
        assert!(!lo || hi, "{axis} >= that turns off as the viewport grows");
        let (lo, hi) = grow(&format!("({axis} <= {v})"));
        assert!(lo || !hi, "{axis} <= that turns on as the viewport grows");
    }
});
