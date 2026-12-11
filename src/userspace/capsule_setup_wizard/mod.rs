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

//! The setup wizard capsule, service `app.setup_wizard`: its baked artifacts,
//! the spawn entry, `outcome`, `outcome_rule` and its lifecycle state.

mod embed;
#[cfg(feature = "microkernel-setup-wizard")]
mod outcome;
#[cfg(feature = "microkernel-setup-wizard")]
mod outcome_rule;
mod spawn;
mod state;

#[cfg(feature = "microkernel-setup-wizard")]
pub use outcome::{ended, Ended};
pub use spawn::spawn_setup_wizard_capsule;
pub use state::shared_state;
