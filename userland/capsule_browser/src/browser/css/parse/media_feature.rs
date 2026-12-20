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

use nonos_toolkit::animation;

use crate::browser::css::calc::viewport;

/* Verdict for one parenthesized media feature against the cascade's
 * viewport (calc/viewport.rs), its height too, and a desktop: mouse pointer,
 * hover, landscape, light scheme. Reduced motion is the setting the process
 * follows (nonos_toolkit::animation), so a page that offers a still version
 * shows it to a person who turned motion off.
 * Unknown features fail closed so a block written for capabilities we lack
 * cannot restyle the page. */
pub(super) fn feature_matches(body: &str, viewport_w: u32) -> bool {
    if let Some(verdict) = super::media_range::range(body, viewport_w) {
        return verdict;
    }
    let (name, value) = match body.find(':') {
        Some(c) => (body[..c].trim(), Some(body[c + 1..].trim())),
        None => (body.trim(), None),
    };
    if let Some(verdict) = super::media_resolution::resolution(name, value) {
        return verdict;
    }
    let h = viewport::height();
    match (name, value) {
        ("max-width", Some(v)) => len_px(v).is_some_and(|px| viewport_w <= px),
        ("min-width", Some(v)) => len_px(v).is_some_and(|px| viewport_w >= px),
        ("width", Some(v)) => len_px(v) == Some(viewport_w),
        ("max-height", Some(v)) => len_px(v).is_some_and(|px| h <= px),
        ("min-height", Some(v)) => len_px(v).is_some_and(|px| h >= px),
        ("orientation", Some(v)) => v == "landscape",
        ("prefers-color-scheme", Some(v)) => v == "light",
        ("prefers-reduced-motion", Some(v)) => v == motion(),
        ("prefers-reduced-motion", None) => !animation::enabled(),
        ("prefers-contrast", Some(v)) => v == "no-preference",
        ("hover" | "any-hover", Some(v)) => v == "hover",
        ("pointer" | "any-pointer", Some(v)) => v == "fine",
        ("hover" | "any-hover" | "pointer" | "any-pointer", None) => true,
        _ => false,
    }
}

/* The one value of prefers-reduced-motion that holds now. */
fn motion() -> &'static str {
    match animation::enabled() {
        true => "no-preference",
        false => "reduce",
    }
}

/* px, em and rem bounds; media queries resolve em against the 16px initial
 * font size, never the element's. */
fn len_px(v: &str) -> Option<u32> {
    let v = v.trim();
    /* Zero is the one length CSS lets go without a unit. */
    if v.parse::<f32>() == Ok(0.0) {
        return Some(0);
    }
    if let Some(n) = v.strip_suffix("px") {
        return n.trim().parse::<f32>().ok().map(|f| (f + 0.5) as u32);
    }
    for unit in ["rem", "em"] {
        if let Some(n) = v.strip_suffix(unit) {
            return n.trim().parse::<f32>().ok().map(|f| (f * 16.0 + 0.5) as u32);
        }
    }
    None
}
