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

//! `free_after_stop`: an `IrqMutex` taken back from a CPU that halted
//! holding it, for the power-off wipe.

use super::state::IrqMutex;

impl<T> IrqMutex<T> {
    /// See `smp::StopPhase::free`: nothing before every other CPU has halted.
    pub(crate) fn free_after_stop(&self) {
        crate::smp::free_after_stop(&self.inner);
    }
}
