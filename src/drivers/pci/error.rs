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

pub use super::error_kinds::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PciError {
    InvalidBus(u8),
    InvalidDevice(u8),
    InvalidFunction(u8),
    InvalidOffset(u16),
    UnalignedAccess { offset: u16, alignment: u8 },
    ProtectedRegister { offset: u16 },
    ReadOnlyRegister { offset: u16 },
    SecurityViolation(SecurityViolation),
    InvalidBarIndex(u8),
    InvalidBarAddress(u64),
    BarTooLarge { size: u64, max: u64 },
    BarOverlapsProtected { address: u64, region: ProtectedRegion },
    BarNotPresent(u8),
    BarTypeMismatch { index: u8, expected: BarType, found: BarType },
    DeviceBlocked { vendor: u16, device: u16 },
    DeviceNotAllowed { vendor: u16, device: u16 },
    DeviceNotFound,
    NoDevicesFound,
    CapabilityNotFound(u8),
    InvalidCapabilityPointer(u8),
    MsiNotSupported,
    MsixNotSupported,
    MsixTableAccessFailed,
    MsixVectorOutOfRange { vector: u16, max: u16 },
    ConfigAccessFailed { bus: u8, device: u8, function: u8, offset: u16 },
    BusMasterNotEnabled,
    MemorySpaceNotEnabled,
    IoSpaceNotEnabled,
    InterruptDisabled,
    PcieNotSupported,
    PcieSpeedNotSupported(u8),
    PcieLinkTrainingFailed,
    PcieLinkDown,
    AcsNotSupported,
    AcsViolation(AcsViolation),
    IommuNotAvailable,
    DmaProtectionFailed,
    PowerManagementFailed(PmError),
    HotplugFailed(HotplugError),
    ResourceAllocationFailed,
    BridgeConfigFailed,
    RootComplexError,
    ManagerNotInitialized,
    AlreadyInitialized,
    InternalError(&'static str),
}

impl PciError {
    pub fn is_fatal(&self) -> bool {
        matches!(
            self,
            PciError::RootComplexError
                | PciError::BridgeConfigFailed
                | PciError::PcieLinkDown
                | PciError::InternalError(_)
        )
    }

    pub fn is_security_related(&self) -> bool {
        matches!(
            self,
            PciError::SecurityViolation(_)
                | PciError::DeviceBlocked { .. }
                | PciError::DeviceNotAllowed { .. }
                | PciError::ProtectedRegister { .. }
                | PciError::BarOverlapsProtected { .. }
                | PciError::AcsViolation(_)
                | PciError::DmaProtectionFailed
        )
    }

    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            PciError::DeviceNotFound
                | PciError::CapabilityNotFound(_)
                | PciError::MsiNotSupported
                | PciError::MsixNotSupported
                | PciError::BarNotPresent(_)
        )
    }
}

impl From<SecurityViolation> for PciError {
    fn from(v: SecurityViolation) -> Self {
        PciError::SecurityViolation(v)
    }
}

impl From<PmError> for PciError {
    fn from(e: PmError) -> Self {
        PciError::PowerManagementFailed(e)
    }
}

impl From<HotplugError> for PciError {
    fn from(e: HotplugError) -> Self {
        PciError::HotplugFailed(e)
    }
}

pub type Result<T> = core::result::Result<T, PciError>;
