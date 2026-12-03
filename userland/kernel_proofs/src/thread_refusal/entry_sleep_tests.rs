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

//! A sleep never lands over a kill (L77d, L77e): the guard is read whole,
//! whitespace aside, and sits before its one store under its one lock, so
//! neither a guard moved below the store nor one asked and then ignored
//! passes.

const SLEEP: &str = include_str!("../../../../src/process/scheduler/dispatch/sleep_enter.rs");
#[test]
fn a_sleep_never_lands_over_a_kill() {
    // The default-action Stop this held to the same guard went with the
    // signal-return hook, the only path that reached it.
    let (flat, dead) = (|s: &str| s.split_whitespace().collect::<String>(), DEAD);
    let s = flat(&SLEEP[SLEEP.find("fn enter_sleep(").expect("enter_sleep")..]);
    let guard =
        s.find(&format!("|s|!matches!(**s,{dead}));if!live{{return;}}remove_from_run_queue"));
    assert!(guard.expect("the sleep's guard") < s.find("=ProcessState::Sleeping").unwrap());
    assert_eq!(s.matches("state.lock()").count(), 1);
}

const DEAD: &str = "ProcessState::Zombie(_)|ProcessState::Terminated(_)";
