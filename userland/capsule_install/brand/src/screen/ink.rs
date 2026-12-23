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

//! Text in the faces of the brand. Every size comes from the layout of the
//! canvas, so a canvas the compositor could not halve gets its type scaled
//! with everything else.

use alloc::string::String;
use core::ops::Range;

use crate::{line_h, measure, text, Face};
use nonos_app_skeleton::PaintBuffer;

use super::canvas::Canvas;
use super::layout::Layout;
use super::wrap::cut;

/// How a run of text is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Title,
    /// The one thing a screen is about: a disk, a percentage.
    Lead,
    /// Body text, and the same at the heavier weight.
    Body,
    Strong,
    Hint,
    /// A number among them, in digits of one width.
    Figure,
    /// A hash or an identifier, to compare by eye.
    Code,
}

impl Style {
    pub fn face(self) -> Face {
        match self {
            Self::Title | Self::Lead | Self::Strong => Face::Headline,
            Self::Body | Self::Hint => Face::Body,
            Self::Figure | Self::Code => Face::Mono,
        }
    }

    pub fn px(self, l: &Layout) -> f32 {
        match self {
            Self::Title => l.title_px,
            Self::Lead => l.body_px * 1.4,
            Self::Body | Self::Strong => l.body_px,
            Self::Hint | Self::Figure => l.hint_px,
            Self::Code => l.hint_px * 0.9,
        }
    }

    /// From one line to the next.
    pub fn step(self, l: &Layout) -> u32 {
        match self {
            Self::Hint | Self::Figure | Self::Code => l.hint_h,
            _ => l.line_h,
        }
        .max(line_h(self.face(), self.px(l)))
    }
}

/// Setup keeps its text as Latin-1, where 0xD8 is the Ø.
pub fn latin1(s: &[u8]) -> String {
    s.iter().map(|&b| b as char).collect()
}

pub fn surface<'a>(cv: &'a mut Canvas) -> PaintBuffer<'a> {
    PaintBuffer {
        pixels: cv.buf,
        stride_words: cv.spx as u32,
        width: cv.l.width,
        height: cv.l.height,
    }
}

/// `s` with the top of its line box at `y`; returns the x after it.
pub fn put(cv: &mut Canvas, x: u32, y: u32, s: &str, how: Style, c: u32) -> u32 {
    let px = how.px(&cv.l);
    text(&mut surface(cv), x, y, s, how.face(), c, px)
}

/// `s` from the start of `span`, cut to end clear of what stands at its end.
pub fn put_short(cv: &mut Canvas, span: Range<u32>, y: u32, s: &str, how: Style, c: u32) {
    let l = cv.l;
    let room = span.end.saturating_sub(span.start + l.px(12));
    put(cv, span.start, y, &cut(s, room, |s| width(&l, s, how)), how, c);
}

pub fn width(l: &Layout, s: &str, how: Style) -> u32 {
    measure(s, how.face(), how.px(l), 0.0)
}
