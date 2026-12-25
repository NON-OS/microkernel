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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;

/// Four ascending bars ending at `right_x`. Signal is the driver's 0..=100 RSSI
/// percentage, so an unlit bar means the driver reported that little, not that
/// the panel failed to read it.
pub fn draw_bars(fb: &mut PaintBuffer, right_x: u32, cy: i32, signal: u8) {
    let (r, s) = (roles(), scale());
    let bar_w = 3u32;
    let gap = 3u32;
    let lit = lit(signal);
    for i in 0..4u32 {
        let h = s.px(4 + i * 3);
        let x = right_x - s.px((4 - i) * (bar_w + gap));
        let top = cy - (h / 2) as i32;
        if top < 0 {
            continue;
        }
        let argb = if i < lit { r.accent.argb() } else { r.border_strong.argb() };
        fb.fill_round(x, top as u32, s.px(bar_w), h, s.px(1), argb);
    }
}

/// How many of the four bars a signal lights: a quarter of 0..=100 each,
/// rounded up, so any signal at all lights one.
fn lit(signal: u8) -> u32 {
    (u32::from(signal.min(100)) * 4).div_ceil(100)
}

/// A signal that lights one bar or none, said as weak.
pub fn weak(signal: u8) -> bool {
    lit(signal) <= 1
}

/// The signal said in words, from the bars it lights, so the words and the
/// bars never disagree: three or four is strong, two good, one or none weak.
pub fn signal_words(signal: u8) -> &'static str {
    match lit(signal) {
        3.. => STRONG,
        2 => GOOD,
        _ => WEAK,
    }
}

pub const STRONG: &str = "Strong signal";
pub const GOOD: &str = "Good signal";
pub const WEAK: &str = "Weak signal";
