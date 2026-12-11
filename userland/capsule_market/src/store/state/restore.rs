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

//! A local listing read back from the disk at start. It passes every check a
//! new publish does (ingest/load/local.rs, local.rs), and it must list the id
//! its file is named by, so a file renamed on disk is not taken for another.

use super::{NotKept, Store};
use crate::ingest::{load_local, IngestError};
use crate::verify::Verifier;

/// Why a listing read back was not kept.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NotRestored {
    /// The ingest refused it, as it would a publish.
    Refused(IngestError),
    /// It lists an id other than the one its file is named by.
    Misnamed,
    /// The store did not keep it, as it would not a publish.
    NotKept(NotKept),
}

impl Store {
    /// The keys the person trusts, in the order they were trusted.
    pub fn trusted_keys(&self) -> &[[u8; 32]] {
        &self.trusted
    }

    pub fn restore_local<V: Verifier>(
        &mut self,
        verifier: &V,
        file_id: &str,
        blob: &[u8],
    ) -> Result<(), NotRestored> {
        let verified = load_local(blob, verifier).map_err(NotRestored::Refused)?;
        if verified.index.entries.first().map(|e| e.listing_id.as_str()) != Some(file_id) {
            return Err(NotRestored::Misnamed);
        }
        self.keep_local(verified).map_err(NotRestored::NotKept)
    }
}
