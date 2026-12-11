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
//! The crowd: agents work at their doors, walk the streets between them
//! after an edit, stand blocked while halted, celebrate a moment when their
//! tests have just passed, and wait by the hall with no file; each is drawn
//! in the colour of what it does, and shows through a wall as a silhouette.

use city_neon::avatar::{draw, trim};
use city_neon::crowd::{crowd, door, Doing, CHEER_MS};
use city_neon::gbuf::{kind, Gbuf, Texel};
use city_neon::iso::View;
use city_neon::palette::*;
use city_neon::paths::route;
use city_neon::plate;
use nonos_city::City;
use nonos_eventlog::*;

fn edit(c: &mut City, t: u64, agent: u16, path: &str) {
    c.apply_event(t, &Event::Edit(Edit { task: 1, agent, added: 90, removed: 0, size: 9, path }));
}

#[test]
fn agents_work_walk_wait_and_stand_blocked_by_their_records() {
    let mut c = City::new();
    edit(&mut c, 1, 0, "src/a.rs");
    edit(&mut c, 100_000, 0, "net/b.rs");
    let at = |c: &City, t| crowd(c, t)[0];
    let mid = at(&c, 100_000 + 1_000);
    assert_eq!(mid.doing, Doing::Walking);
    let done = at(&c, 400_000);
    assert_eq!((done.doing, done.at), (Doing::Working, door(&c, Some(1), 0, 400_000)));
    c.agents[0].halted = true;
    assert_eq!(at(&c, 400_000).doing, Doing::Blocked);
    c.agents[0].halted = false;
    c.agents[0].building = None;
    assert_eq!(at(&c, 400_000).doing, Doing::Waiting);
}

#[test]
fn an_agent_celebrates_a_moment_when_its_tests_have_all_passed() {
    let mut c = City::new();
    c.apply_event(
        1,
        &Event::TaskOpen(TaskOpen {
            task: 1,
            agent: 0,
            role: Role::Builder,
            parent: 1,
            title: "t",
        }),
    );
    edit(&mut c, 2, 0, "src/a.rs");
    let run = TestRun {
        task: 1,
        passed: 4,
        failed: 0,
        ignored: 0,
        duration_ms: 9,
        sealed: false,
        suite: "",
    };
    c.apply_event(500_000, &Event::TestRun(run));
    assert_eq!(crowd(&c, 500_100)[0].doing, Doing::Celebrating);
    assert_eq!(crowd(&c, 500_000 + CHEER_MS)[0].doing, Doing::Working);
}

#[test]
fn a_walk_turns_only_at_right_angles() {
    let r = route((3, 900), (1700, -40));
    assert_eq!((r[0], r[4]), ((3, 900), (1700, -40)));
    assert!(r.windows(2).all(|w| w[0].0 == w[1].0 || w[0].1 == w[1].1));
}

#[test]
fn a_figure_shows_its_state_and_through_a_wall() {
    assert_eq!(
        [
            trim(Doing::Working),
            trim(Doing::Celebrating),
            trim(Doing::Blocked),
            trim(Doing::Waiting)
        ],
        [MAGENTA, CYAN, RED, AMBER]
    );
    let mut c = City::new();
    edit(&mut c, 1, 0, "src/a.rs");
    let p = crowd(&c, 400_000)[0];
    let v = View::centred(p.at.0, p.at.1, (40, 40), 0);
    let mut open = Gbuf::new(80, 60);
    draw(&mut open, &v, &p);
    assert!(open.kind.iter().filter(|&&k| k == kind::LEFT).count() > 30, "the figure is drawn");
    let mut walled = Gbuf::new(80, 60);
    for i in 0..80 * 60 {
        let (x, y) = ((i % 80) as i64, (i / 80) as i64);
        walled.put((x, y), i32::MAX, kind::RIGHT, 0, Texel { albedo: SLATE, emit: 0 });
    }
    draw(&mut walled, &v, &p);
    let named = walled.albedo.iter().filter(|&&a| a != SLATE).count() as i64;
    assert_eq!(named, plate::width(p.id) * 8 + 1, "the wall stays in front but for the plate");
    assert!(walled.emit.iter().any(|&e| e != 0), "and the figure glows through it");
}
