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

//! From a prompt to a program in one step: the specification, the sealed
//! tests and the plan are written from what the user asks (`hall.rs`), the
//! user reads the tests and approves them once, and the agents build the
//! program into the same folder (`build.rs`), which stays an ordinary
//! folder the user can edit and build again.

use std::path::Path;

use super::build::{build_folder, Built};
use super::config::Config;
use super::hall::hall;
use crate::engine::Engine;
use crate::purse::Keyring;

/// Writes the project for `prompt` into `folder`, shows `approve` the plan
/// and the sealed tests with their seal root, and builds it when the user
/// approves. None when the user did not: the project stays, unbuilt, and
/// building it later asks for the approval again.
pub fn new_project<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    (prompt, folder): (&str, &Path),
    approver: [u8; 32],
    approve: &mut dyn FnMut(&str) -> bool,
) -> Result<Option<Built>, String> {
    if folder.join("PROMPT").exists() {
        return Err(format!(
            "{} is a project already: `forge run {}` builds it again",
            folder.display(),
            folder.display()
        ));
    }
    let shown = hall(engine, cfg, prompt, folder)?;
    if !approve(&shown) {
        return Ok(None);
    }
    build_folder(engine, keyring, cfg, folder, approver).map(Some)
}
