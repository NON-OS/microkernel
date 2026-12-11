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

//! `domain_root`: the second-level root of a live domain, read under the
//! the state lock of caller; `DomainNotFound` for a free or out-of-range id.

use crate::arch::x86_64::iommu::globals::state::VtdState;
use crate::arch::x86_64::iommu::types::{DomainId, VtdError, MAX_VTD_DOMAINS};

/// The second-level root of a live domain, read under the lock of the caller.
pub(super) fn domain_root(state: &VtdState, domain: DomainId) -> Result<u64, VtdError> {
    let index = domain.as_u16() as usize;
    if index >= MAX_VTD_DOMAINS || !state.domains[index].used {
        return Err(VtdError::DomainNotFound);
    }
    Ok(state.domains[index].root)
}
