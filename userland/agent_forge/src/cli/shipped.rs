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

//! The models the roles ask when the user names none: one set per machine
//! class, abi/engine.toml `[agents_*]`, held equal to this table by
//! agent_forge_proofs. A class is chosen as engine.tide chooses a tier: by
//! the free memory at start against the `free_mib` of the tier of its name.

use tide_engine::tiers::{model_mib, CLASSES, RESERVE_MIB};

/// The agents of one machine class.
#[derive(Debug, PartialEq, Eq)]
pub struct Agents {
    /// The class, as `[tier_*]` names it.
    pub class: &'static str,
    /// The tier every role asks.
    pub roles: &'static str,
    /// The tier a coder is moved to once it has repeated a failed change.
    pub coder_up: Option<&'static str>,
}

pub static AGENTS: [Agents; 4] = [
    Agents { class: "4g", roles: "coder-1.5b", coder_up: None },
    Agents { class: "8g", roles: "coder-7b", coder_up: None },
    Agents { class: "16g", roles: "coder-7b", coder_up: Some("coder-14b") },
    Agents { class: "32g", roles: "coder-14b", coder_up: Some("coder-32b") },
];

impl Agents {
    /// The tiers the class loads, one at a time.
    pub fn tiers(&self) -> impl Iterator<Item = &'static str> {
        [Some(self.roles), self.coder_up].into_iter().flatten()
    }

    /// The free memory the class is chosen at, and the cache of one
    /// session there: `free_mib` and `kv_mib` of the tier of its name.
    fn tier(&self) -> Option<(u64, u64)> {
        CLASSES.iter().find(|c| c.name == self.class).map(|c| (c.free_mib, c.kv_mib))
    }

    pub fn free_mib(&self) -> Option<u64> {
        self.tier().map(|t| t.0)
    }

    /// What the class holds in memory at most: its largest model whole,
    /// since the forge holds one model at a time, one session cache, and
    /// the reserve left to the rest of the system. None if the model set
    /// or the tiers do not name what it names.
    pub fn need_mib(&self) -> Option<u64> {
        let largest = self.tiers().map(model_mib).collect::<Option<Vec<u64>>>()?.into_iter().max();
        Some(largest? + self.tier()?.1 + RESERVE_MIB)
    }
}

/// The agents of the largest class a machine with `free_mib` free reaches.
pub fn agents_for(free_mib: u64) -> Result<&'static Agents, String> {
    AGENTS.iter().rev().find(|a| a.free_mib().is_some_and(|f| f <= free_mib)).ok_or_else(|| {
        format!(
            "{free_mib} MiB of memory is free, less than the smallest set of models takes \
             ({} MiB); name the models to use with --models",
            AGENTS[0].free_mib().unwrap_or_default()
        )
    })
}

/// The agents of the class `name`, for a run that names its class.
pub fn agents_named(name: &str) -> Result<&'static Agents, String> {
    let known = || AGENTS.iter().map(|a| a.class).collect::<Vec<_>>().join(", ");
    AGENTS.iter().find(|a| a.class == name).ok_or_else(|| format!("--class is one of {}", known()))
}
