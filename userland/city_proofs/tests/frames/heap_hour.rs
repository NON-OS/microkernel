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

//! An hour of the City holds its heap: each look drawn and graded with the
//! City's clock moving through an hour, so its buildings age and its kept
//! towers are drawn again as their stains step, holds no more once its
//! caches have filled than it held then.

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::live;
use super::neon::neon_city;
use crate::city::looks::{Look, Looks};

const W: u32 = 320;
const H: u32 = 180;
/// An hour, a frame every five seconds of the City's clock.
const HOUR_MS: u64 = 3_600_000;
const STEP_MS: u64 = 5_000;
/// What the heap may move over the second half hour: a few small blocks.
const SLACK: isize = 4 << 10;

#[test]
fn an_hour_of_the_city_holds_its_heap() {
    let city = neon_city();
    let mut looks = Looks::default();
    let mut px = vec![0u32; (W * H) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    for look in [Look::Ascii, Look::Neon] {
        let mut seen = Vec::new();
        for (f, t) in (0..HOUR_MS).step_by(STEP_MS as usize).enumerate() {
            looks.before(theme, true, None);
            let at = (city.t_ms + t, f as u64 * 16);
            looks.draw(look, &city, at, (&mut px, W as usize), (W, H)).unwrap();
            looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), true);
            if t % 60_000 == 0 {
                seen.push(live());
            }
        }
        // The kept towers fill and are drawn again as their stains step for
        // the first twenty minutes or so; from the half hour on the heap
        // holds within SLACK, and ends no higher than SLACK over it.
        let settled = seen[seen.len() / 2];
        let (lo, hi) =
            seen[seen.len() / 2..].iter().fold((isize::MAX, 0), |(l, h), &b| (l.min(b), h.max(b)));
        assert!(hi - lo <= SLACK, "{} grew over its second half hour: {seen:?}", look.name());
        assert!(seen[seen.len() - 1] - settled <= SLACK, "{} ended higher: {seen:?}", look.name());
    }
}
