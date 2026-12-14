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
//! The one table of publishes waiting on the person (pending.rs) and the one
//! of receipts quoted for them (kept.rs), each behind a lock, though the
//! keyring answers one request at a time.

use spin::Mutex;

use super::kept::KeptTable;
use super::pending::Pending;

static TABLE: Mutex<Pending> = Mutex::new(Pending::new());
static KEPT: Mutex<KeptTable> = Mutex::new(KeptTable::new());

pub fn with<R>(f: impl FnOnce(&mut Pending) -> R) -> R {
    f(&mut TABLE.lock())
}

/// The receipts quoted at publish (kept.rs).
pub fn kept<R>(f: impl FnOnce(&mut KeptTable) -> R) -> R {
    f(&mut KEPT.lock())
}
