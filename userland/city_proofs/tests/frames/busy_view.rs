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

//! The City at the busiest view a person can bring it to: the recorded city
//! with 48 more agents sent to its files and the neon view stood as far back
//! as it goes, so the whole city is in view. There too the neon looks hold
//! no more than the probe asked for them, and on a heap about as large as
//! they need, their caches given the room the City gives them
//! (capsule_city city/budget.rs), each frame is drawn or gives way to the
//! Blueprint and says so: no block the City could not do without is
//! refused (counted.rs refuses a block past its cap, and a refused one the
//! City cannot do without ends the test binary).

use city_neon::iso::FARTHEST;
use nonos_city::City;
use nonos_eventlog::{Edit, Event};
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::{cap_from_now, from_now, live, peak};
use super::neon::neon_city;
use crate::city::looks::{Look, Looks, NEON_BYTES_PER_PX, NO_ROOM};

const MIB: usize = 1 << 20;
const W: u32 = 1920;
const H: u32 = 1080;

/// The test city with agents 16 to 63 each editing a file.
fn busiest() -> City {
    let mut city = neon_city();
    let (n, t) = (city.buildings.len(), city.t_ms);
    for k in 16..64u16 {
        let path = city.buildings[(k as usize * 13) % n].path.clone();
        let edit =
            Edit { task: 900 + k as u32, agent: k, added: 1, removed: 0, size: 9, path: &path };
        city.apply_event(t, &Event::Edit(edit));
    }
    city
}

/// Three frames of `look` drawn and graded with the view `out` steps back,
/// the caches given `room()` each frame: every answer.
fn frames(
    city: &City,
    look: Look,
    out: u32,
    room: &dyn Fn() -> Option<usize>,
) -> Vec<Result<(), &'static str>> {
    let mut px = vec![0u32; (W * H) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let mut looks = Looks::default();
    (0..out).for_each(|_| looks.zoom(false));
    let mut said = Vec::new();
    for f in 0..3 {
        looks.before(theme, true, room());
        said.push(looks.draw(look, city, (city.t_ms, f * 16), (&mut px, W as usize), (W, H)));
        looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), true);
    }
    assert!(px.iter().any(|&p| p != 0), "{} drew nothing", look.name());
    said
}

/* Stood far back the keys of the chunks in sight were gathered one a run of
 * a row, some half a million, and held: 8 MiB past what the probe asks. */
#[test]
fn stood_far_back_the_neon_looks_take_no_more_than_the_probe_asked_for() {
    let city = busiest();
    let k = (H as usize).div_ceil(540).max(2);
    let asked = (W as usize / k) * (H as usize / k) * NEON_BYTES_PER_PX;
    for look in [Look::Ascii, Look::Neon] {
        for out in 0..=FARTHEST {
            let base = live();
            from_now();
            let _ = frames(&city, look, out, &|| Some(0));
            let (window, trail) = ((W * H * 4) as usize, (W * H * 4) as usize);
            let took = (peak() - base) as usize - window - trail;
            assert!(
                took <= asked,
                "{} {out} back took {took} B, the probe asks {asked}",
                look.name()
            );
        }
    }
}

/* Given room as the frame began, before the neon buffers were held, the
 * caches of the first frame took what the grade's copy of the picture then
 * could not have. */
#[test]
fn on_a_heap_about_as_large_as_neon_needs_each_frame_draws_or_gives_way() {
    let city = busiest();
    for look in [Look::Ascii, Look::Neon] {
        let mut drawn = false;
        for mib in (26..=40).step_by(2) {
            let (base, size) = (live(), mib * MIB);
            let room =
                || Some(size.saturating_sub((live() - base) as usize).saturating_sub(size / 4));
            cap_from_now(Some(size));
            let said = frames(&city, look, FARTHEST, &room);
            cap_from_now(None);
            for s in &said {
                assert!(matches!(s, Ok(()) | Err(NO_ROOM)), "{} on {mib} MiB: {s:?}", look.name());
            }
            drawn |= said.iter().all(Result::is_ok);
        }
        assert!(drawn, "{} drew itself on none of the heaps", look.name());
    }
}
