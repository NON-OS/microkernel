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
//! The neon look lights again only the rows whose inputs changed, and keeps
//! the rest of its last lit frame (city_neon relight.rs). Over the recorded
//! 16-agent run, with the clock running, jumping, the camera moving, the
//! world changing under it (agents sent to work) and focus switched, every
//! frame the kept path gives is the frame a fresh renderer gives for the
//! same inputs.

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::{Edit, Event};

/// `city` with agent `k` sent to work on a file: a world change.
fn worked(mut city: City, k: u16) -> City {
    let n = city.buildings.len();
    let path = city.buildings[(k as usize * 13) % n].path.clone();
    let t = city.t_ms;
    let edit = Edit { task: 900 + k as u32, agent: k, added: 1, removed: 0, size: 9, path: &path };
    city.apply_event(t, &Event::Edit(edit));
    city
}

#[test]
fn every_cached_frame_is_the_frame_drawn_afresh() {
    let base = replay(TERMINAL16).expect("the recorded log reads");
    let busy = worked(worked(base.clone(), 20), 33);
    let (w, h) = (192, 108);
    let mut cached = Neon::new();
    let mut t = base.t_ms;
    let mut kept = 0;
    for frame in 0..160u64 {
        // The clock runs a 60 Hz frame, and now and then jumps a second.
        t += if frame % 37 == 0 { 1_000 } else { 16 };
        let city = if (frame / 40) % 2 == 0 { &base } else { &busy };
        let centre = match frame / 20 % 4 {
            0 => (TILE * 4, TILE * 4),
            1 => (TILE * 4 + TILE / 2, TILE * 4),
            2 => (TILE * 3, TILE * 5),
            _ => (TILE * 4, TILE * 4),
        };
        cached.focus = frame % 50 < 45;
        let before = cached.out.clone();
        cached.render(city, t, centre, 2, w, h);
        let mut fresh = Neon::new();
        fresh.focus = cached.focus;
        fresh.render(city, t, centre, 2, w, h);
        assert_eq!(cached.out, fresh.out, "frame {frame}");
        kept += usize::from(before == cached.out);
    }
    assert!(kept > 0, "the cache kept frames on this run");
}
