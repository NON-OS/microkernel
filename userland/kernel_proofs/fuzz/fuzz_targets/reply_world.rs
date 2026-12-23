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

//! Any run of calls, kernel sends, receives, direct, redirect and named
//! replies, give-ups and deaths, for four callers and three
//! servers, through the pure rules of `src/syscall/microkernel/ipc/
//! pending_reply` mounted by path and driven as their wrappers drive them,
//! against a model of the calls written from the rules' own words: a reply
//! answers only a call its server has dequeued and never one twice; a
//! direct reply takes the call the server took last when it is the
//! caller's, else that caller's oldest dequeued call; a redirect reply takes
//! the call the server took last; a dead server names every live caller it
//! still owed, and a dead caller's calls leave every queue; no server holds
//! more than 64 calls or 8 of one caller's, and no empty queue is kept.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/ipc/pending_reply"]
mod pending_reply {
    pub mod death;
    pub mod entry;
    pub mod give_up_rule;
    pub mod queue;
    pub mod reply_rule;
    pub mod served;
    pub mod served_rule;
    pub mod share;

    /// The death rule, for the checks outside this module.
    pub fn on_death(
        queues: &mut queue::Queues,
        dead: u32,
        inbox: &str,
    ) -> alloc::vec::Vec<(u32, u64)> {
        death::on_death(queues, dead, inbox)
    }
}

#[path = "reply_world_model.rs"]
mod model;

#[path = "reply_world_steps.rs"]
mod steps;

#[path = "reply_world_named.rs"]
mod named;

fuzz_target!(|data: &[u8]| {
    let mut w = model::World::default();
    for step in data.chunks_exact(2).take(400) {
        w.step(step[0], step[1]);
        w.check();
    }
});
