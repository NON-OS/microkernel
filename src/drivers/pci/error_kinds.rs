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

//! The finer kinds a `PciError` carries: the protection a request broke,
//! the region it reached, BAR, ACS, power and hotplug failures.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityViolation {
    UnauthorizedConfigWrite,
    RomBaseModification,
    BusMasterWithoutApproval,
    BarProgrammingBlocked,
    ExpansionRomBlocked,
    InterruptLineModification,
    BridgeWindowModification,
    VendorIdTampering,
    ClassCodeTampering,
    MaxViolations,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectedRegion {
    LegacyBios,
    KernelCode,
    KernelData,
    PageTables,
    IoapicMmio,
    LocalApicMmio,
    ReservedMemory,
    AcpiRegion,
    PciConfigSpace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarType {
    Memory32,
    Memory64,
    Io,
    NotPresent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcsViolation {
    SourceValidation,
    TranslationBlocking,
    P2PRequestRedirect,
    P2PCompletionRedirect,
    UpstreamForwarding,
    P2PEgressControl,
    DirectTranslatedP2P,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PmError {
    D0TransitionFailed,
    D1TransitionFailed,
    D2TransitionFailed,
    D3HotTransitionFailed,
    D3ColdTransitionFailed,
    PmeNotSupported,
    PmeEnableFailed,
    InvalidPowerState(u8),
    TransitionTimeout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotplugError {
    SlotNotPresent,
    SlotOccupied,
    SlotEmpty,
    PowerFault,
    AttentionButtonPressed,
    CardNotSeated,
    InterLockOpen,
    CommandTimeout,
    SurpriseRemoval,
}
