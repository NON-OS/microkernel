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

//! The floor shadow recorded after the data volume of the machine opened
//! (NKA-2026-006): the rollback index the loader accepted on this boot,
//! kept in the key header when it is higher than the shadow there. The
//! loader holds its floor at the larger of the TPM floor and this shadow,
//! so a TPM clear or a deleted floor pair no longer lets an older kernel
//! boot; the current one boots and the loader raises the TPM back to it.
//! The write is a disk write, made only on a boot that keeps
//! (key_header_io.rs); a refused or failed write is said and changes
//! nothing else.

use super::key_header_io::{read_key_sector, write_key_sector};
use super::shadow_field::raised;

/// The rollback index the loader accepted, from its record; a refused
/// record is said and raises nothing.
fn accepted() -> Option<u64> {
    match crate::boot::handoff::api::rollback_facts()? {
        Ok(facts) => Some(facts.index),
        Err(refusal) => {
            crate::log::warn!("[DATA] floor shadow not raised: {}", refusal.as_str());
            None
        }
    }
}

/// Raise the shadow to the accepted index of this boot, if it is higher.
pub(super) fn record() {
    let Some(index) = accepted() else {
        return;
    };
    let Ok(sector) = read_key_sector() else {
        return;
    };
    let Some(sector) = raised(&sector, index) else {
        return;
    };
    match write_key_sector(&sector) {
        Ok(()) => crate::log::info!("[DATA] floor shadow raised to rollback index {}", index),
        Err(e) => crate::log::warn!("[DATA] floor shadow not written: {:?}", e),
    }
}
