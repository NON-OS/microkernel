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

//! MMIO grant types: `MmioMapRequest`, `MmioMapResult` and `MmioMapError`,
//! whose refusals include exposing the MSI-X table or PBA.

#[derive(Debug, Clone, Copy)]
pub struct MmioMapRequest {
    pub device_id: u64,
    pub claim_epoch: u64,
    pub bar_index: u8,
    pub offset: u64,
    pub length: u64,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct MmioMapResult {
    pub user_va: u64,
    pub length: u64,
    pub grant_id: u64,
}

// `WouldExposeMsixTable` and `WouldExposePba` fire when the request
// would let a capsule write directly into the MSI-X table or its
// pending-bit array. The kernel owns those regions outright; capsule
// access goes through `MkPciConfigWrite` and the MSI-X bind path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioMapError {
    NotClaimed,
    StaleEpoch,
    UnknownDevice,
    BadBarIndex,
    NotMmioBar,
    BadAlignment,
    BadRange,
    ZeroLength,
    Overflow,
    UnsupportedFlags,
    NoVaSpace,
    MapFailed,
    WouldExposeMsixTable,
    /// The kernel maps the range itself with two memory types.
    MixedMemoryType,
    WouldExposePba,
    /// The pages touch RAM, the kernel image or an IOMMU (forbidden.rs).
    Forbidden,
    /// The BAR runs into a range firmware keeps for itself.
    FirmwareReserved,
    /// Write-combining asked on a BAR that is not prefetchable (cache.rs,
    /// memory_type.rs).
    WcNotPrefetchable,
    /// Write-combining asked for pages reaching past the BAR (cache.rs).
    WcPastBar,
}
