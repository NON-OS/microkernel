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

//! What the address bar says at the right end of its text, and the room
//! it takes there: why its host is spelled out (shell/host_shown.rs)
//! before a page cut short. The words that say why take what room they
//! need, never more than half the text, and a shorter form where the
//! whole sentence would take more; the cut page takes what its words need
//! at the text size in force.

use nonos_app_skeleton::measure_ttf;
use nonos_toolkit::design::scale::scale;

use super::geometry::notice_w;
use crate::browser::shell::host_shown::{words, Doubt};

/// The size and the gap before the words, in logical pixels.
pub const NOTICE_PX: f32 = 13.0;
pub const NOTICE_GAP: u32 = 8;
pub const TRUNCATED: &str = "page truncated";

/// The words and their room, gap included, beside address text `text_w`
/// wide, or None for an address with nothing to say.
pub fn notice(doubt: Option<Doubt>, truncated: bool, text_w: u32) -> Option<(&'static str, u32)> {
    let Some(d) = doubt else {
        return truncated.then(|| (TRUNCATED, notice_w()));
    };
    Some(fit(words(d), short_words(d), text_w))
}

/// How the network the window is on stands, when it is not up, in the
/// words that fit beside address text `text_w` wide (net/mixnet/standing.rs
/// `words`): said only when the address has nothing of its own to say.
pub fn network_notice(
    said: Option<(&'static str, &'static str)>,
    text_w: u32,
) -> Option<(&'static str, u32)> {
    said.map(|(long, short)| fit(long, short, text_w))
}

/* `long` when it takes no more than half the text, else `short`, held to
 * the half; with the room it takes, gap included. */
fn fit(long: &'static str, short: &'static str, text_w: u32) -> (&'static str, u32) {
    let half = text_w / 2;
    match room(long) <= half {
        true => (long, room(long)),
        false => (short, room(short).min(half)),
    }
}

/// The room `words` take at the notice's size, gap included, with the
/// edge a glyph's ink may reach past its advance: given just its advance,
/// the last letter was clipped by a pixel.
pub fn room(words: &str) -> u32 {
    let s = scale();
    measure_ttf(words, s.font(NOTICE_PX)).max(0) as u32 + s.px(NOTICE_GAP) + s.px(INK_EDGE)
}

/* How far a glyph's ink may reach past its advance, in logical pixels. */
const INK_EDGE: u32 = 2;

/// The words that say why in the least room.
pub fn short_words(d: Doubt) -> &'static str {
    match d {
        Doubt::LookAlike => "Look-alike letters",
        Doubt::Hidden => "Hidden characters",
    }
}
