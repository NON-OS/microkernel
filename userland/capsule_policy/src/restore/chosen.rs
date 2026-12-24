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

//! Fields a setter changed before the restore finished. The restore puts
//! back what an earlier boot kept, and that used to undo a change made in
//! the meantime, which Settings had been told was made. A field set in that
//! window keeps the new value, and the keeper writes it once the restore is
//! done. No crate paths here but the restore's own, so the host proofs
//! mount this file as it is.

use alloc::vec::Vec;

use nonos_policy_proto::Field;
use spin::Mutex;

static CHOSEN: Mutex<Vec<Field>> = Mutex::new(Vec::new());

/// `field` was just set: noted when the restore has yet to finish.
pub fn set(field: Field) {
    if super::settled() {
        return;
    }
    let mut chosen = CHOSEN.lock();
    if !chosen.contains(&field) {
        chosen.push(field);
    }
}

/// Whether the restore must leave `field` as it was set since.
pub fn kept_back(field: Field) -> bool {
    CHOSEN.lock().contains(&field)
}

/// Whether any field was set before the restore finished.
pub fn any() -> bool {
    !CHOSEN.lock().is_empty()
}
