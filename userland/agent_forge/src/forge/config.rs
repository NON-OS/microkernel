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

//! What a run is given beyond its prompt and tests.

use std::path::PathBuf;

use agent_graph::{Allowance, Unit};

use crate::purse::Machine;

/// The most attempts a task gets when its user sets none: abi/engine.toml
/// `[agents_v1]` attempts. With four, tier-2 projects of the benchmark
/// ended exhausted that ship with six.
pub const ATTEMPTS: u64 = 6;

#[derive(Clone, Debug)]
pub struct Config {
    /// The model of each role, in `Role::ALL` order.
    pub models: [String; 4],
    /// The coder a task asks once it has repeated a failed change: a larger
    /// model, where the first one keeps writing the same wrong code.
    pub coder_up: Option<String>,
    /// The limit of each task.
    pub limit: Allowance,
    /// Whether testers add tests to each green change.
    pub testers: bool,
    /// The most tokens one answer of each role may have, in `Role::ALL` order.
    pub answer_tokens: [u32; 4],
    /// How many plans the planner may offer before the run gives up.
    pub plans: u32,
    pub seed: u64,
    /// Who the user allows every agent to pay, each up to its task NOX
    /// limit; none, and no agent may pay at all.
    pub pay: Vec<[u8; 20]>,
    /// The chain every allowance names, and the most one payment may pay in
    /// fees there. The keyring that signs a payment holds its transaction to
    /// both; none is set until the user names them, and no chain is 0.
    pub chain: u64,
    pub max_fee: u128,
    /// Toolchains the boxes may run, each bound read-only at its own path.
    pub tools: Vec<PathBuf>,
    /// The bonded machine the receipt of a shipped run is signed for; none, and
    /// the package ships with no signed receipt.
    pub machine: Option<Machine>,
    /// Who is told each step of a build as it happens, for a person
    /// watching it; none, and the build says nothing until it ends.
    pub say: Option<fn(&str)>,
    /// The model files of this build as `models.lock` keeps them; a run
    /// left unfinished goes on only with the files it was made with.
    pub pins: Option<String>,
    /// The folder a shipped run keeps its log in for the city; none, and the
    /// log stays only in the run folder.
    pub city: Option<PathBuf>,
}

impl Config {
    pub fn new(models: [String; 4]) -> Config {
        let mut limit = Allowance::default();
        limit.set(Unit::Tokens, 120_000);
        limit.set(Unit::Wall, 1800);
        limit.set(Unit::Attempts, ATTEMPTS);
        Config {
            models,
            coder_up: None,
            limit,
            testers: true,
            answer_tokens: [240, 1500, 800, 400],
            plans: 3,
            seed: 1,
            pay: Vec::new(),
            chain: 0,
            max_fee: 0,
            tools: Vec::new(),
            machine: None,
            say: None,
            pins: None,
            city: None,
        }
    }

    /// Tells whoever watches the build one line; no one, and it is dropped.
    pub fn tell(&self, line: &str) {
        if let Some(say) = self.say {
            say(line);
        }
    }
}
