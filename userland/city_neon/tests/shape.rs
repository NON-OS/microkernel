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
//! Shapes: the top tier of an overhang is wider than the one under it, edits
//! earn setbacks, the landmark of a district is taller and crowned with a spire,
//! and the files of a district rise with how much the district holds.

use city_neon::building::{landmark, spec, tiers};
use city_neon::crown::Crown;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn tiers_step_in_with_edits_and_out_for_an_overhang() {
    let o = tiers(20, 0, Crown::Overhang);
    assert!(o[1].1 < o[0].1, "the top tier stands out past the one under it");
    let set = tiers(20, 2, Crown::Flat);
    assert!(set[2].1 > set[1].1 && set[1].1 > set[0].1, "setbacks step in");
    assert_eq!(
        tiers(20, 2, Crown::Flat).iter().map(|t| t.0).sum::<i64>(),
        20,
        "every floor is in a tier"
    );
}

#[test]
fn a_landmark_is_taller_and_wears_a_spire() {
    let mut c = City::new();
    c.apply_event(
        1,
        &Event::Edit(Edit { task: 1, agent: 0, added: 400, removed: 0, size: 9, path: "src/a.rs" }),
    );
    let s = spec(&c, 0, (1_000_000, 0), 4);
    let l = landmark(s);
    assert!(l.floors > s.floors && l.crown == Crown::Spire);
    assert_eq!(l.state.risen, l.floors, "a risen landmark stands whole");
}

#[test]
fn a_busy_districts_files_rise_higher() {
    let mut c = City::new();
    let edit = |c: &mut City, path: &str| {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent: 0, added: 400, removed: 0, size: 9, path }),
        );
    };
    edit(&mut c, "small/a.rs");
    for i in 0..40 {
        edit(&mut c, &format!("big/f{i}.rs"));
    }
    let small = spec(&c, 0, (1_000_000, 0), 4).floors;
    let big = spec(&c, 1, (1_000_000, 0), 4).floors;
    assert!(big > small, "{big} floors downtown, {small} in a district of one");
}
