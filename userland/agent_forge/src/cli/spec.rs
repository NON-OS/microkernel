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
//! `forge spec <prompt> <project>`: the specification of the project and sealed
//! tests, written by the model of the planner from the prompt of the user, for the
//! user to read and approve.

use std::fs;
use std::path::Path;

use super::args::Args;
use super::config::config;
use super::pins::{keep_pins, pins};
use super::run::engine;
use crate::forge::{hall as town_hall, write_spec, HALL};

pub fn spec(a: &Args, prompt_file: &Path, project: &Path) -> Result<String, String> {
    let prompt =
        fs::read_to_string(prompt_file).map_err(|e| format!("{}: {e}", prompt_file.display()))?;
    write_spec(&mut engine(a)?, &config(a)?, &prompt, project)
}

/// `forge hall <goal> <project>`: the spec, the sealed tests and the plan,
/// written from the goal of the user, with the models that wrote them pinned.
pub fn hall(a: &Args, goal_file: &Path, project: &Path) -> Result<String, String> {
    let goal =
        fs::read_to_string(goal_file).map_err(|e| format!("{}: {e}", goal_file.display()))?;
    let cfg = config(a)?;
    keep_pins(&project.join(HALL), &pins(a, &cfg.models, cfg.coder_up.as_deref())?)?;
    town_hall(&mut engine(a)?, &cfg, &goal, project)
}
