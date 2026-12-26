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

//! A frame that changed a band of rows only, drawn and copied in that band.
//!
//! A frame that changed only part of the screen (a lit menu row, the clock,
//! the dock, a toast, a dragged icon) was drawn whole: both surfaces cleared
//! and painted again, then compared and copied, every row of the screen, for
//! the few rows that changed. Now the rows the frame's parts span are the
//! band: only they are cleared before the painters draw, and only they are
//! compared and copied. The painters draw in the band alone: every primitive
//! leaves the other rows as they were (toolkit paint/clip.rs). A frame drawn
//! whole is unchanged.
//!
//! On a surface kept as two backings the frame the compositor reads is on
//! one, and the other holds either an older frame or, when the compositor
//! refused the last one, the newest. Each surface keeps the rows its two
//! backings may differ in and which of them holds the newest frame
//! (`Pair`). Before a band frame the hidden backing is made the newest
//! frame outside the band: the rows apart are copied over it from the shown
//! one, unless it is the newest already. The band is then drawn straight on
//! the hidden backing, which the compositor is not reading, and no frame is
//! kept on the heap for it. A band frame is new, and shown, when the hidden
//! backing then differs from the screen in any row. On one backing the band
//! is drawn on the heap frame and copied, so the screen never shows a band
//! half drawn.

/// Rows `start..end` of a surface; empty when `start >= end`.
pub type Rows = (u32, u32);

/// No rows.
pub const NONE: Rows = (0, 0);

/// Every row.
pub const ALL: Rows = (0, u32::MAX);

/// What one surface's two backings hold: the rows they may differ in, and
/// whether the hidden one holds the newest frame (the compositor has not
/// taken it). Every row, and the shown one newest, until a frame is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pair {
    pub apart: Rows,
    pub hidden_newest: bool,
}

impl Pair {
    pub const fn new() -> Self {
        Pair { apart: ALL, hidden_newest: false }
    }
}

impl Default for Pair {
    fn default() -> Self {
        Self::new()
    }
}

/// The desk's and the chrome's pair.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Apart {
    pub desk: Pair,
    pub chrome: Pair,
}

impl Apart {
    pub const fn new() -> Self {
        Apart { desk: Pair::new(), chrome: Pair::new() }
    }
}

impl Default for Apart {
    fn default() -> Self {
        Self::new()
    }
}

/// The band of a frame whose parts are `parts`: the rows from the top of the
/// highest to the bottom of the lowest, inside a surface `height` rows tall.
/// None for no part.
pub fn band_of(parts: &[(u32, u32, u32, u32)], height: u32) -> Option<Rows> {
    let tops = parts.iter().filter(|p| p.2 > 0 && p.3 > 0);
    let start = tops.clone().map(|p| p.1).min()?;
    let end = tops.map(|p| p.1.saturating_add(p.3)).max()?.min(height);
    (start < end).then_some((start, end))
}

/// Draw a band frame of `words` pixels, `row_words` a row, with `draw`, and
/// leave band `rows` of it on the surface at `target`, every painter kept to
/// those rows (toolkit paint/clip.rs). `shown` is the backing on screen and
/// `pair` what the two hold. On one backing `back` holds a frame of the
/// surface already and is drawn on, then the band copied; on two the band is
/// drawn straight on `target` and `back` is not used. Whether the frame is
/// new, and the rows the two backings may differ in after it.
pub fn draw_band(
    back: &mut [u32],
    (target, shown): (u64, u64),
    (words, row_words): (usize, usize),
    (rows, pair): (Rows, Pair),
    draw: impl FnOnce(u64),
) -> (bool, Rows) {
    if row_words == 0 || (shown == target && back.len() != words) {
        return (false, pair.apart);
    }
    let height = (words / row_words) as u32;
    let span = |r: Rows| {
        let (a, b) = (r.0.min(height) as usize, r.1.min(height) as usize);
        (a * row_words)..(b.max(a) * row_words)
    };
    let kept = |va: u64| {
        nonos_toolkit::paint::clip::set_rows(rows.0, rows.1);
        draw(va);
        nonos_toolkit::paint::clip::every_row();
    };
    if shown == target {
        kept(back.as_mut_ptr() as u64);
        // SAFETY: `target` is the caller's mapped surface of `words` pixels,
        // the same span every painter writes, and `back` is a separate
        // allocation.
        let surface = unsafe { core::slice::from_raw_parts_mut(target as *mut u32, words) };
        let band = span(rows);
        let mut wrote = false;
        for (dst, src) in
            surface[band.clone()].chunks_mut(row_words).zip(back[band].chunks(row_words))
        {
            if dst != src {
                dst.copy_from_slice(src);
                wrote = true;
            }
        }
        return (wrote, NONE);
    }
    // SAFETY: `shown` is the caller's other mapped backing of the same
    // `words` pixels, which nothing writes while the shell paints (the
    // compositor maps it read only), and it is not `target`.
    let on_screen = unsafe { core::slice::from_raw_parts(shown as *const u32, words) };
    let apart = match pair.hidden_newest {
        true => pair.apart,
        false => {
            let behind = span(pair.apart);
            // SAFETY: `target` is the caller's hidden backing of `words`
            // pixels, which the compositor is not reading; this view ends
            // before the painters write it.
            let surface = unsafe { core::slice::from_raw_parts_mut(target as *mut u32, words) };
            surface[behind.clone()].copy_from_slice(&on_screen[behind]);
            NONE
        }
    };
    kept(target);
    // SAFETY: as above; the painters are done with `target`.
    let surface = unsafe { core::slice::from_raw_parts(target as *const u32, words) };
    let apart = join(apart, rows);
    let differ = span(apart);
    let new = surface[differ.clone()] != on_screen[differ];
    (new, if new { apart } else { NONE })
}

/// Rows `a` and `b` both span, as one band.
pub fn join(a: Rows, b: Rows) -> Rows {
    match (a.0 >= a.1, b.0 >= b.1) {
        (true, _) => b,
        (_, true) => a,
        _ => (a.0.min(b.0), a.1.max(b.1)),
    }
}
