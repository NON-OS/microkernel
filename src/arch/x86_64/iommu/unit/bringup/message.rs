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

//! `reason`: the short log text for a VT-d bring-up failure, such as a
//! unit firmware left enabled or an exhausted table allocator.

use crate::arch::x86_64::iommu::types::VtdError;

pub(super) fn reason(e: VtdError) -> &'static [u8] {
    match e {
        VtdError::FirmwareOwnsUnit => b"firmware owns the unit",
        VtdError::Timeout => b"unit did not acknowledge",
        VtdError::PageTableExhausted => b"out of frames for tables",
        VtdError::TableUnreachable => b"table outside the directmap",
        VtdError::DomainTableFull => b"more devices than bindings",
        VtdError::InvalidationRejected => b"unit refused a queued invalidation",
        VtdError::QueueHeadOutOfRange => b"unit's queue head is past its ring",
        _ => b"unexpected error",
    }
}
