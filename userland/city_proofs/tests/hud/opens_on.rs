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

//! The page a recording opens on. The recording a frame-time build ships
//! (vectors/terminal16.nevl) holds the builds of 16 builders and no goal,
//! crew or tokens, so it opens on Watch, the city itself; a recorded run of
//! agents at work opens on Work. The tape is folded as the City folds it
//! when it opens one (capsule_city recordings.rs, from_logs).

use city_proofs::TERMINAL16;
use nonos_city::{City, Tape};

use super::city::hud::opens_on;
use super::city::mode::Mode;
use super::work::PALINDROME;

fn opens(log: &[u8]) -> Mode {
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(log).expect("a log that reads");
    opens_on(&tape.head().work)
}

#[test]
fn the_shipped_recording_of_builds_opens_on_the_city() {
    assert_eq!(opens(TERMINAL16), Mode::Watch);
}

#[test]
fn a_recorded_run_of_agents_at_work_opens_on_work() {
    assert_eq!(opens(PALINDROME), Mode::Work);
}

#[test]
fn a_city_with_nothing_in_it_opens_on_the_city() {
    assert_eq!(opens_on(&City::new().work), Mode::Watch);
}
