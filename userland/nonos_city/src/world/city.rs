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
//! The whole city, and the one way it changes: `apply`, record by record.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_eventlog::{Event, Record};

use super::landmarks::*;
use super::parts::*;

/// Sparks and ships kept for drawing; older ones have faded or sailed.
pub const SPARKS_KEPT: usize = 64;
pub const SHIPS_KEPT: usize = 12;
/// Distinct peers the Agora remembers.
pub const PEERS_KEPT: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct City {
    pub districts: Vec<District>,
    pub buildings: Vec<Building>,
    pub agents: Vec<Agent>,
    pub tasks: BTreeMap<u32, Task>,
    pub capsules: Vec<Capsule>,
    pub sparks: Vec<Spark>,
    pub boxes: BoxTally,
    /// Every refusal seen, a box counted by what it refused.
    pub refusals: u64,
    pub power: Power,
    pub ships: Vec<Ship>,
    pub hall: Hall,
    pub agora: Agora,
    /// Lookups the fold keeps beside the lists: the building of a file, a
    /// the block of district name still filling, the rezoned district of a task.
    pub by_path: BTreeMap<String, usize>,
    pub by_district: BTreeMap<String, usize>,
    pub rezoned: BTreeMap<u32, String>,
    pub next_block: u32,
    /// Records applied, and the time of the last one.
    pub records: u64,
    pub t_ms: u64,
}

impl City {
    pub fn new() -> City {
        City { next_block: super::layout::FIRST_DISTRICT, ..City::default() }
    }

    /// Folds one record in. The city after the records of a log is a function
    /// of those records alone: replaying them draws the same city.
    pub fn apply(&mut self, record: &Record<'_>) {
        self.apply_shifted(record, 0);
    }

    /// Folds a record whose log began `shift` ms after the log the city
    /// times count from: the records of a fork, laid on the clock of its parent.
    pub fn apply_shifted(&mut self, record: &Record<'_>, shift: u64) {
        let t = record.head.t_ms + shift;
        if let Ok(event) = record.event() {
            self.apply_event(t, &event);
        }
        self.records += 1;
        self.t_ms = t;
    }

    pub fn apply_event(&mut self, t: u64, event: &Event<'_>) {
        match event {
            Event::TaskOpen(e) => self.task_open(t, e),
            Event::TaskClose(e) => self.task_close(t, e),
            Event::Edit(e) => self.edit(t, e),
            Event::TestRun(e) => self.test_run(t, e),
            Event::Refusal(e) => self.refusal(t, e),
            Event::CapsuleStart(e) => self.capsule_start(t, e),
            Event::CapsuleExit(e) => self.capsule_exit(t, e),
            Event::BoxRun(e) => self.box_run(t, e),
            Event::ComputeLoad(e) => self.compute_load(t, e),
            Event::EngineStats(e) => self.engine_stats(t, e),
            Event::EngineWave(e) => self.engine_wave(t, e),
            Event::EngineReplay(e) => self.engine_replay(e),
            Event::EngineAgent(e) => self.engine_agent(t, e),
            Event::BuildDone(e) => self.build_done(t, e),
            Event::Wallet(e) => self.wallet(t, e),
            Event::Permission(e) => self.permission(t, e),
            Event::SealedApproval(e) => self.sealed_approval(t, e),
            Event::Command(e) => self.command(t, e),
            Event::PeerVisit(e) => self.peer_visit(t, e),
            Event::Message(e) => self.message(t, e),
            Event::Seal(_) | Event::Fork(_) | Event::Unknown { .. } => {}
        }
    }

    /// The agent with this id, met now if it was not before.
    pub(crate) fn agent(&mut self, id: u16, t: u64) -> &mut Agent {
        let at = match self.agents.iter().position(|a| a.id == id) {
            Some(at) => at,
            None => {
                self.agents.push(Agent {
                    id,
                    role: nonos_eventlog::Role::Builder,
                    task: None,
                    building: None,
                    seen_ms: t,
                    halted: false,
                });
                self.agents.len() - 1
            }
        };
        let agent = &mut self.agents[at];
        agent.seen_ms = t;
        agent
    }
}

/// Pushes onto a list kept to its last `cap` entries.
pub(crate) fn keep_last<T>(list: &mut Vec<T>, item: T, cap: usize) {
    if list.len() == cap {
        list.remove(0);
    }
    list.push(item);
}
