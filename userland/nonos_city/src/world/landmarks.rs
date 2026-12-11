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
//! town hall and the Agora. Each names the kinds that change it.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_eventlog::BOX_KINDS;

/// A running or ended capsule, a house in the kernel quarter
/// (`capsule_start`, `capsule_exit`, `refusal` with `killed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capsule {
    pub pid: u32,
    pub name: String,
    pub caps: u64,
    /// What the attestation registry measured it as when it was first seen;
    /// all zeros when the registry had no entry for it.
    pub measurement: [u8; 32],
    pub started_ms: u64,
    pub exited_ms: Option<u64>,
    pub killed: bool,
    pub plot: u32,
}

/// A refusal striking the invisible wall (`refusal`, `box_run`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spark {
    pub t_ms: u64,
    /// The house it struck, an index into `capsules`, or None for a box.
    pub capsule: Option<usize>,
    pub killed: bool,
    pub weight: u32,
}

/// The power plant: the engine load, or the machine until an engine
/// reports (`engine_stats`, `compute_load`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Power {
    pub load_permille: u16,
    pub from_engine: bool,
    pub t_ms: u64,
    pub model: String,
    pub tide: Tide,
}

/// The most sessions the plant keeps for agents, the bound per of the engine
/// model a window (`engine_agent`, abi/event_log.md).
pub const SESSIONS_KEPT: usize = 128;

/// The turbines: Tide waves, the jury re-runs, and the agents' sessions
/// by the session of the engine id (`engine_wave`, `engine_replay`,
/// `engine_agent`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tide {
    pub waves: u64,
    pub tokens: u64,
    pub last_wave: u64,
    pub t_ms: u64,
    pub replayed: u32,
    pub matched: u32,
    pub sessions: BTreeMap<u64, Session>,
}

/// The session of an agent as the engine last reported it: the tokens its latest
/// request made, its rate in thousandths of a token a second, its priority,
/// and whether it is idle (0), running (1) or asleep (2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub t_ms: u64,
    pub produced: u32,
    pub tokens_per_s_milli: u32,
    pub priority: u8,
    pub state: u8,
}

/// A finished build at the harbour (`build_done`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ship {
    pub t_ms: u64,
    pub ok: bool,
    pub sealed: bool,
    pub target: String,
}

/// The town hall: the user decisions and the treasury (`permission`,
/// `test_sealed`, `sealed_approval`, `command`, `wallet`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Hall {
    pub grants: u32,
    pub withdrawals: u32,
    pub approvals: u32,
    pub rejections: u32,
    /// Sealed suites awaiting the user, by the digest an approval covers.
    pub pending: BTreeMap<[u8; 32], String>,
    pub laws: BTreeMap<String, String>,
    pub earned: u128,
    pub spent: u128,
    pub escrowed: u128,
    pub slashed: u128,
    pub last_ms: u64,
}

/// The Agora: other cities met over Nym (`peer_visit`, `message`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Agora {
    pub peers: Vec<[u8; 32]>,
    pub visits: u32,
    pub messages_in: u32,
    pub messages_out: u32,
    pub last_ms: u64,
}

/// The refusals of the last box report by kind (`box_run`).
pub type BoxTally = [u32; BOX_KINDS];
