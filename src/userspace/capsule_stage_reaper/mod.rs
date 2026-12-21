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
//! The broker kill of the ADR 0004 stage lane, service `test.stage_reaper`:
//! its baked artifacts and the spawn entry. Behind
//! `nonos-capsule-stage-reaper`, which needs `nonos-staged-load`: the one
//! capsule that holds ProcessControl to kill the installer mid-stage.

#[cfg(feature = "nonos-release")]
compile_error!("the stage reaper is a development test and never ships in a release");

mod embed;
mod spawn;

pub use spawn::spawn_stage_reaper_capsule;
