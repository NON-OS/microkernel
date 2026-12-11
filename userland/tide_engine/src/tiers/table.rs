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
//! The classes as abi/engine.toml [tiers_v1] lays them out, smallest first;
//! tide_engine_proofs holds the two equal.

/// Memory left to the rest of the system on every class, in MiB.
pub const RESERVE_MIB: u64 = 384;

/// How the weights of a member are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Whole, in memory.
    Held,
    /// Through the tide, at most `window_mib` of it in memory at once: two
    /// of its largest units, checked when it is opened.
    Streamed { window_mib: u64 },
}

/// A model of a class: its tier in the model set and the role it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub tier: &'static str,
    pub role: &'static str,
    pub mode: Mode,
}

/// A machine class: the least free memory at start it takes, its agents,
/// how many keep their caches resident, one resident cache, and its models.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    pub name: &'static str,
    pub free_mib: u64,
    pub agents: u32,
    pub agents_resident: u32,
    pub kv_mib: u64,
    pub members: &'static [Member],
}

const fn held(tier: &'static str, role: &'static str) -> Member {
    Member { tier, role, mode: Mode::Held }
}

const fn streamed(tier: &'static str, role: &'static str, window_mib: u64) -> Member {
    Member { tier, role, mode: Mode::Streamed { window_mib } }
}

pub static CLASSES: [Class; 5] = [
    Class {
        name: "4g",
        free_mib: 1700,
        agents: 4,
        agents_resident: 3,
        kv_mib: 64,
        members: &[streamed("coder-1.5b", "all", 64)],
    },
    Class {
        name: "8g",
        free_mib: 5632,
        agents: 8,
        agents_resident: 3,
        kv_mib: 128,
        members: &[held("coder-7b", "coder"), streamed("r1-qwen-7b", "planner", 384)],
    },
    Class {
        name: "16g",
        free_mib: 12800,
        agents: 32,
        agents_resident: 12,
        kv_mib: 704,
        members: &[
            streamed("coder-32b", "coder", 768),
            streamed("r1-llama-70b", "planner", 1280),
            held("coder-0.5b", "draft"),
        ],
    },
    Class {
        name: "32g",
        free_mib: 27500,
        agents: 64,
        agents_resident: 8,
        kv_mib: 704,
        members: &[
            held("coder-32b", "coder"),
            streamed("r1-llama-70b", "planner", 1280),
            streamed("qwen3-30b-a3b", "reviewer", 1024),
        ],
    },
    Class {
        name: "64g",
        free_mib: 56000,
        agents: 128,
        agents_resident: 24,
        kv_mib: 704,
        members: &[
            held("coder-32b", "coder"),
            held("qwen3-30b-a3b", "reviewer"),
            streamed("r1-llama-70b", "planner", 1280),
        ],
    },
];
