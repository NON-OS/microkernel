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
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::key_entry::KeyEntry;
use crate::store::made::Made;
use crate::store::offered::Offer;

pub struct Store {
    pub(in crate::store) entries: BTreeMap<u32, KeyEntry>,
    /// The low half of the next id (insert.rs).
    pub(in crate::store) next_id: u32,
    /// This run's generation, the top half of every id it makes.
    pub(in crate::store) generation: u16,
    /// The last wallet made for each owner (`store/made.rs`).
    pub(in crate::store) made: Vec<Made>,
    /// The words of a backup file each owner had opened, until it says
    /// whether to restore them (`store/offered.rs`).
    pub(in crate::store) offers: Vec<Offer>,
}
