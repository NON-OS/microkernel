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
//! What a host may add to a wave besides its rows: a lane to run between
//! units, the experts of a fitted model kept in memory, a profile to record.

use super::{ExpertCache, Profile};
use core::cell::RefCell;

#[derive(Clone, Copy, Default)]
pub struct Hooks<'a> {
    /// Called after each unit: where an interactive lane runs its own
    /// tokens, so a chat waits for a unit and never for a whole wave.
    pub between: Option<&'a dyn Fn()>,
    /// The experts of a fitted model, read from memory rather than the drive.
    pub experts: Option<&'a ExpertCache>,
    /// Where the wave records which experts its rows chose.
    pub profile: Option<&'a RefCell<Profile>>,
}
