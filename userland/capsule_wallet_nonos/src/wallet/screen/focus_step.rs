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

//! Keyboard focus over the controls a screen drew, in the order it drew
//! them (screen/hits.rs): forward and back by one, both wrapping. Pure: the
//! caller says how many controls there are.

/// The place after `at` (before it, with `back`) among `n`, wrapping; 0 when
/// there is nothing to focus.
pub fn step(n: usize, at: usize, back: bool) -> usize {
    if n == 0 {
        return 0;
    }
    let at = settle(n, at);
    if back {
        if at == 0 {
            n - 1
        } else {
            at - 1
        }
    } else {
        (at + 1) % n
    }
}

/// `at` when it names one of `n` controls, else the first.
pub fn settle(n: usize, at: usize) -> usize {
    if at < n {
        at
    } else {
        0
    }
}

/// Keep a content control inside the visible band without scrolling past the page.
pub fn reveal(scroll: u32, limit: u32, top: u32, bottom: u32, y: u32, height: u32) -> u32 {
    if y < top {
        return scroll.saturating_sub(top - y).min(limit);
    }
    let distance = if height > bottom.saturating_sub(top) {
        y - top
    } else {
        y.saturating_add(height).saturating_sub(bottom)
    };
    scroll.saturating_add(distance).min(limit)
}
