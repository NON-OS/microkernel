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

//! A run that ships replays to `shipped`, and every prefix of it to the
//! state the run was in at that point.

use agent_graph::replay::{Project, Status};
use agent_graph::state::State;

use crate::fixture::{graph, shipping, tree, APPROVER, CLI, CORE};

#[test]
fn the_shipping_run_replays_to_shipped() {
    let g = graph();
    let records = shipping(&g);
    let p = Project::replay(&g, &records).unwrap_or_else(|r| panic!("{}: {}", r.seq, r.why));
    assert_eq!(p.status(), Status::Shipped);
    assert_eq!(p.approver, Some(APPROVER));
    assert_eq!(p.green, Some(tree(3)));
    assert_eq!(p.shipped, Some((tree(3), [0xAA; 32])));
    assert!(p.runs.iter().all(|r| r.state == State::Merged && r.examples.len() == 1));
    assert_eq!(p.log.next, records.len() as u64);
}

#[test]
fn every_prefix_replays_to_where_the_run_was() {
    let g = graph();
    let records = shipping(&g);
    let mut live = Project::new(&g).unwrap_or_else(|why| panic!("{why}"));
    for n in 0..=records.len() {
        let p =
            Project::replay(&g, &records[..n]).unwrap_or_else(|r| panic!("{}: {}", r.seq, r.why));
        let states: Vec<State> = p.runs.iter().map(|r| r.state).collect();
        let live_states: Vec<State> = live.runs.iter().map(|r| r.state).collect();
        assert_eq!((states, p.green, p.log), (live_states, live.green, live.log), "prefix {n}");
        if let Some(r) = records.get(n) {
            live.apply(r).unwrap_or_else(|r| panic!("{}: {}", r.seq, r.why));
        }
    }
}

#[test]
fn the_status_follows_the_run() {
    let g = graph();
    let records = shipping(&g);
    let at = |n: usize| Project::replay(&g, &records[..n]).map(|p| p.status()).ok();
    assert_eq!(at(0), Some(Status::Unapproved));
    assert_eq!(at(1), Some(Status::Unapproved));
    assert_eq!(at(2), Some(Status::Running));
    assert_eq!(at(records.len()), Some(Status::Shipped));
    let core_merged =
        Project::replay(&g, &records[..8]).map(|p| p.runs[usize::from(CORE)].state).ok();
    assert_eq!(core_merged, Some(State::Merged));
    let cli_waits = Project::replay(&g, &records[..8]).map(|p| p.runs[usize::from(CLI)].state).ok();
    assert_eq!(cli_waits, Some(State::Pending));
}
