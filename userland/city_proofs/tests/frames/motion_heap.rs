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
//! Motion keeps the heap of the City flat: each look drawn and graded frame
//! after frame with its decoration moving and the trail on, as paint.rs
//! draws it, holds to the byte what it held once its caches had filled.

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::live;
use super::neon::neon_city;
use crate::city::looks::{Look, Looks};

const W: u32 = 320;
const H: u32 = 180;
const FRAMES: u64 = 480;
const WARM: u64 = 40;

#[test]
fn motion_keeps_every_looks_heap_flat() {
    let city = neon_city();
    let mut looks = Looks::default();
    let mut px = vec![0u32; (W * H) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let mut deco = 0u64;
    for look in [Look::Ascii, Look::Neon, Look::Model, Look::Blueprint] {
        let mut seen = Vec::with_capacity((FRAMES / WARM) as usize);
        for f in 0..FRAMES {
            deco += 16;
            looks.before(theme, true, None);
            looks.draw(look, &city, (city.t_ms, deco), (&mut px, W as usize), (W, H)).unwrap();
            looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), true);
            if f % WARM == WARM - 1 {
                seen.push(live());
            }
        }
        // The tower sprites fill at tower_kept::BUDGET a frame, so the
        // heap settles in the first frames (240 for the neon city after the
        // ASCII one, whose sprites are a step closer); over the second half
        // it holds to the byte.
        let half = seen.len() / 2;
        let settled = seen[half];
        assert!(
            seen[half..].iter().all(|&b| b == settled),
            "{} grew under motion: {seen:?}",
            look.name()
        );
    }
}
