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
//! The look on screen, said on the serial line once the first frame drawn in
//! it is painted, so a gate that steps the looks with D waits for the picture
//! it asked for instead of a fixed time (tools/nonos_city_gate/shots.py): at
//! 3840x2160 a frame can take longer than any fixed wait.

use alloc::format;

use nonos_libc::slice::bytes::debug_line;

use super::looks::Look;

/// Say `look` once it is the look just painted at `w`x`h`; `said` holds the
/// look last said, so each change is said once.
pub fn painted(said: &mut Option<Look>, look: Look, (w, h): (u32, u32)) {
    if *said == Some(look) {
        return;
    }
    *said = Some(look);
    let line = format!("[CITY-LOOK] {} painted at {w}x{h}\n", look.name());
    debug_line(line.as_ref());
}

/// Say whether the decoration moves once a frame painted that way is
/// painted, so a gate that presses Z waits for the still city it asked for.
pub fn motion_painted(said: &mut Option<bool>, moving: bool, (w, h): (u32, u32)) {
    if *said == Some(moving) {
        return;
    }
    *said = Some(moving);
    let line = format!("[CITY-MOTION] {} at {w}x{h}\n", if moving { "on" } else { "off" });
    debug_line(line.as_ref());
}

/// Say the art direction `key` (index `theme`) once the first frame graded in
/// it is painted, as the look is said above.
pub fn theme_painted(said: &mut Option<usize>, theme: usize, key: &str, (w, h): (u32, u32)) {
    if *said == Some(theme) {
        return;
    }
    *said = Some(theme);
    let line = format!("[CITY-THEME] {key} painted at {w}x{h}\n");
    debug_line(line.as_ref());
}

/// Say that `look` gave way to the Blueprint for want of memory.
pub fn gave_way(look: Look) {
    let line = format!("[CITY-LOOK] {}: not enough memory, the Blueprint is shown\n", look.name());
    debug_line(line.as_ref());
}
