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

//! `Send` and `Sync` for `IrqMutex<T>` when `T: Send`, matching the inner
//! spin mutex.

use super::state::IrqMutex;

// SAFETY: The interior Mutex is Send when T: Send. IrqMutex adds only
// the IF mask on top, which does not change Send/Sync semantics.
unsafe impl<T: Send> Send for IrqMutex<T> {}
// SAFETY: as for spin::Mutex: the inner lock lets one holder at a time reach
// the T, so sharing the IrqMutex across CPUs needs only T: Send.
unsafe impl<T: Send> Sync for IrqMutex<T> {}
