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

//! The handoff entropy check: refuses an all-zero RNG seed as
//! `WeakEntropy`.

use super::super::super::types::BootHandoffV1;
use super::super::error::HandoffError;

pub(super) fn check(handoff: &BootHandoffV1) -> Result<(), HandoffError> {
    if handoff.rng.seed32 == [0u8; 32] {
        return Err(HandoffError::WeakEntropy);
    }
    Ok(())
}
