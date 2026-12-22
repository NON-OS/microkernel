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

//! A refreshed consensus waiting to replace the one in use.

use crate::path::Weights;

/// What a refreshed consensus brings beyond its relays.
#[derive(Clone)]
pub struct NextConsensus {
    pub valid_after: u64,
    pub fresh_until: u64,
    pub valid_until: u64,
    pub weights: Weights,
    pub signatures: u8,
    pub srv_current: Option<[u8; 32]>,
    pub srv_previous: Option<[u8; 32]>,
}
