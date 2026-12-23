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

//! An install as both installers drive it: the session and the copy of the
//! tools partition (adr/0024, copy), with the disk under them checked
//! before every write. A tools partition is laid out only when the tools
//! gate passes at the plan, and copied only when it passes again at the
//! copy; a refusal is an install without one, a failed copy no table.

mod decide;
mod planned;
mod planned_text;
mod planned_update;
mod print;
mod progress;
mod run;
mod step;
mod step_tools;
mod target;
mod verify;
mod watched;
mod witness;
mod witness_note;
#[cfg(test)]
mod witness_tests;

pub use planned::{plan_install, NoTools, Planned};
pub use planned_update::plan_update;
pub use print::fingerprint;
pub use progress::{InstallProgress, Toolchains};
pub use run::Install;
pub use target::InstallTarget;
