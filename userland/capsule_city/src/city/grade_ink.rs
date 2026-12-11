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
//! The grade two per-pixel sums (grade.rs): a lit pixel kept fading into
//! the next frame, and a pixel dimmed for the scanline.

/// `now` with `last` kept at `persist` of 256, channel by channel: the brighter
/// of the two, so a lit cell fades over frames instead of going out at once.
pub fn persist(now: u32, last: u32, persist: u32) -> u32 {
    let ch = |s: u32| {
        let held = ((last >> s) & 0xFF) * persist / 256;
        ((now >> s) & 0xFF).max(held) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// `c` at `k` of 256 of its brightness.
pub fn scale(c: u32, k: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}
