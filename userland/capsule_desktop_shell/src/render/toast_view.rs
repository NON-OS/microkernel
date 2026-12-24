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

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::SPACE;
use nonos_toolkit::widgets::rect::contains;
use nonos_toolkit::widgets::{Rect, Surface, Toast};

/// The most bytes a toast's text holds (state/toast/item.rs).
pub const TEXT_MOST: usize = 48;

/// A toast showing `text`, taking as many lines as its words need: a text of
/// `TEXT_MOST` bytes needs a bounded number at any text size, so none is cut.
pub fn toast(text: &str) -> Toast<'_> {
    Toast::new(text).text_lines(TEXT_MOST as u32)
}

/// The height of the tallest toast a text of `TEXT_MOST` bytes makes: of
/// the widest letter, in words of each length from one letter to all of
/// them, since where a line breaks between words can waste its end.
pub fn tallest() -> u32 {
    let text = |k: usize| {
        let word = "W".repeat(k) + " ";
        let mut t = word.repeat(TEXT_MOST / (k + 1) + 1);
        t.truncate(TEXT_MOST);
        t
    };
    (1..=TEXT_MOST).map(|k| toast(&text(k)).size().1).max().unwrap_or(0)
}

pub fn stack(toasts: &[Toast], right: u32, foot: u32, room: u32) -> Vec<Rect> {
    let gap = scale().px(u32::from(SPACE.xs));
    let mut top = foot.saturating_add(gap);
    let mut boxes: Vec<Rect> = toasts
        .iter()
        .rev()
        .map(|t| {
            let (w, h) = t.size();
            let w = w.min(room);
            top = top.saturating_sub(gap).saturating_sub(h);
            Rect { x: right.saturating_sub(w), y: top, w, h }
        })
        .collect();
    boxes.reverse();
    boxes
}

pub fn bounds(boxes: &[Rect]) -> Option<Rect> {
    let x = boxes.iter().map(|b| b.x).min()?;
    let y = boxes.iter().map(|b| b.y).min()?;
    let right = boxes.iter().map(|b| b.x + b.w).max()?;
    let foot = boxes.iter().map(|b| b.y + b.h).max()?;
    Some(Rect { x, y, w: right - x, h: foot - y })
}

pub fn hit(boxes: &[Rect], x: i32, y: i32) -> bool {
    bounds(boxes).is_some_and(|b| contains(b, x, y))
}

pub fn draw(fb: &mut impl Surface, toasts: &[Toast], boxes: &[Rect]) {
    for (toast, at) in toasts.iter().zip(boxes) {
        toast.draw(fb, *at);
    }
}
