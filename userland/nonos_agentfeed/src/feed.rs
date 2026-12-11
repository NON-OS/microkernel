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

//! The kinds the city reads to show agents at work as it happens
//! (abi/event_log_agents.md, .toml): each its fields, and its body.

/// One record of the agent feed.
use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Feed {
    Agent {
        agent: u16,
        role: u8,
        engine: u8,
        model: [u8; 32],
        adapter: [u8; 32],
        boxed: [u8; 32],
        /// The most it may pay for one task, in the smallest unit of NOX; 0 for
        /// a role that never pays, or when the owner lets no one be paid.
        spend_limit: u128,
        name: String,
    },
    Plan {
        tasks: u16,
        planned: bool,
        graph: [u8; 32],
        seal_root: [u8; 32],
        goal: String,
    },
    Attempt {
        task: u32,
        agent: u16,
        attempt: u16,
        base: [u8; 32],
    },
    Tokens {
        task: u32,
        agent: u16,
        role: u8,
        attempt: u16,
        /// The engine session that wrote it those of (Tide, from 1); 0 for none.
        session: u64,
        first: bool,
        last: bool,
        text: String,
    },
    Writing {
        task: u32,
        agent: u16,
        attempt: u16,
        path: String,
    },
    Landed {
        task: u32,
        agent: u16,
        attempt: u16,
        files: u16,
        /// Lines the change adds and removes, over all its files.
        added: u32,
        removed: u32,
        diff: [u8; 32],
        tree: [u8; 32],
    },
    Review {
        task: u32,
        agent: u16,
        attempt: u16,
        verdict: u8,
        reason: String,
    },
    Spend {
        task: u32,
        agent: u16,
        tokens: u64,
        wall_ms: u64,
        nox: u128,
    },
    Refused {
        task: u32,
        agent: u16,
        attempt: u16,
        what: u8,
        path: String,
        reason: String,
    },
    PlanTask {
        task: u32,
        /// The task it follows in the plan, or u32::MAX for none.
        parent: u32,
        role: u8,
        title: String,
    },
    TestCase {
        task: u32,
        attempt: u16,
        sealed: bool,
        result: u8,
        duration_ms: u32,
        name: String,
    },
}

impl Feed {
    /// The kind number of the record.
    pub fn kind(&self) -> u16 {
        match self {
            Feed::Agent { .. } => 0x0104,
            Feed::Plan { .. } => 0x0105,
            Feed::Attempt { .. } => 0x0106,
            Feed::Tokens { .. } => 0x0107,
            Feed::Writing { .. } => 0x0108,
            Feed::Landed { .. } => 0x0109,
            Feed::Review { .. } => 0x010A,
            Feed::Spend { .. } => 0x010B,
            Feed::Refused { .. } => 0x010C,
            Feed::PlanTask { .. } => 0x010D,
            Feed::TestCase { .. } => 0x0203,
        }
    }
}
