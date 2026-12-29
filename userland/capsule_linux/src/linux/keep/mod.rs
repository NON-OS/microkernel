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

//! The kept home's writer, the keep role: the wire from the run role and
//! the rule it feeds the data volume by.

mod client;
pub mod dirty;
mod disk;
pub mod keeper;
pub mod key;
pub mod open;
pub mod record;
mod ring;
// The writer's half of the rule and of the wire is the keep role's, which
// the box capsule leaves out (below); the run role's half stays.
#[cfg_attr(feature = "box-only", allow(dead_code))]
pub mod rule;
mod run;
// The keep role is spawned from the linux capsule alone
// (src/userspace/capsule_linux/install.rs spawn_keep, which holds
// StreamImport): the box capsule is no keep role, so its build has neither
// the role's loop nor the data volume it feeds.
#[cfg(not(feature = "box-only"))]
mod serve;
#[cfg(not(feature = "box-only"))]
mod volume;
#[cfg_attr(feature = "box-only", allow(dead_code))]
pub mod wire;

pub use run::{
    end, forget, keep_on, open, removed, renamed, save_now, sized, state, synced, wants, wrote,
};
#[cfg(not(feature = "box-only"))]
pub use serve::serve;

#[cfg(not(feature = "box-only"))]
pub use wire::home_of;
