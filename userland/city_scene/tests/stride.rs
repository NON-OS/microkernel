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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The running stride of a figure is decoration: drawn at the decorative clock,
//! never the records'. Where it stands is the records', so while it runs the
//! records' clock moves it along the street and the decorative clock only
//! changes its stride; once it has arrived, neither clock moves anything.

use city_scene::{Owner, Scene};
use nonos_city::City;
use nonos_eventlog::*;

/// One agent at work on a file, then sent to another at 1000 ms.
fn city() -> City {
    let mut c = City::new();
    for (t, path) in [(1u64, "src/a.rs"), (1_000, "net/far/z.rs")] {
        let edit = Edit { task: 1, agent: 0, added: 90, removed: 0, size: 9, path };
        c.apply_event(t, &Event::Edit(edit));
    }
    c
}

fn shot(c: &City, now: u64, deco: u64) -> Vec<u32> {
    let mut s = Scene::new();
    s.render_with(c, (now, deco), &Owner::new(), 1600, 180);
    s.canvas.px
}

#[test]
fn while_it_runs_only_the_decorative_clock_changes_its_stride() {
    let c = city();
    let running = 1_000 + 300;
    assert!(shot(&c, running, 0) == shot(&c, running, 0), "drawn twice, the same");
    assert!(shot(&c, running, 0) != shot(&c, running, 270), "the stride did not change");
}

#[test]
fn once_it_has_arrived_no_clock_moves_it() {
    let c = city();
    let settled = 3_600_000;
    let first = shot(&c, settled, 0);
    for (now, deco) in [(settled, 270), (settled + 7_919, 0), (settled * 2, 99_999)] {
        assert!(shot(&c, now, deco) == first, "moved at records {now}, decoration {deco}");
    }
}
