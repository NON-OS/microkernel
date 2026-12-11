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

//! `Cache`: the ARP entries, their count and age counter, and a ring of
//! addresses with an ARP request outstanding.

use super::constants::{ENTRY_CAP, PENDING_CAP};
use super::entry::Entry;

pub struct Cache {
    pub(super) entries: [Option<Entry>; ENTRY_CAP],
    pub(super) len: usize,
    pub(super) next_seq: u64,
    pub(super) pending: [Option<[u8; 4]>; PENDING_CAP],
    pub(super) pending_head: usize,
}
