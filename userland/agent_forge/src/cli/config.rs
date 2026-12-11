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

//! The run configuration the flags name: the model of each role, the coder a
//! repeated failure escalates to, the testers, the bonded machine, the
//! toolchains and the limits.

use std::path::PathBuf;

use agent_graph::Unit;

use super::args::Args;
use super::machine::machine;
use crate::forge::Config;

/// The roles' models when no flag names them: DeepSeek plans and reviews,
/// Qwen codes and tests.
const ROLES: [(&str, &str); 4] = [
    ("planner", "deepseek-coder-1.3b"),
    ("coder", "qwen2.5-coder-1.5b"),
    ("tester", "qwen3-1.7b"),
    ("reviewer", "deepseek-coder-1.3b"),
];

pub fn config(a: &Args) -> Result<Config, String> {
    let models = ROLES.map(|(role, default)| a.get(role).unwrap_or(default).to_string());
    let mut cfg = Config::new(models);
    cfg.testers = a.get("testers") != Some("off");
    cfg.coder_up = a.get("coder-up").map(String::from);
    cfg.machine = machine(a)?;
    cfg.tools =
        a.get("tools").map(|t| t.split(',').map(PathBuf::from).collect()).unwrap_or_default();
    for (flag, unit) in
        [("attempts", Unit::Attempts), ("tokens", Unit::Tokens), ("wall", Unit::Wall)]
    {
        if let Some(v) = a.get(flag) {
            cfg.limit.set(unit, v.parse().map_err(|_| format!("--{flag} is a number"))?);
        }
    }
    Ok(cfg)
}
