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

//! `UefiError` helpers: `as_str` gives each variant a fixed message,
//! alongside the other conversions on the error type.

use super::types::UefiError;
use crate::arch::x86_64::uefi::constants::status;

impl UefiError {
    pub const fn as_str(&self) -> &'static str {
        match self {
            UefiError::NotInitialized => "UEFI not initialized",
            UefiError::AlreadyInitialized => "UEFI already initialized",
            UefiError::RuntimeServicesNotAvailable => "UEFI runtime services not available",
            UefiError::BootServicesExited => "UEFI boot services have exited",
            UefiError::VariableNotFound { .. } => "UEFI variable not found",
            UefiError::VariableWriteFailed { .. } => "UEFI variable write failed",
            UefiError::VariableReadFailed { .. } => "UEFI variable read failed",
            UefiError::InvalidSignature { .. } => "Invalid table signature",
            UefiError::CrcMismatch { .. } => "Table CRC32 verification failed",
            UefiError::SecureBootFailed => "Secure Boot validation failed",
            UefiError::NotInSetupMode => "Not in UEFI Setup Mode",
            UefiError::InvalidGuid => "Invalid GUID format",
            UefiError::BufferTooSmall { .. } => "Buffer too small for data",
            UefiError::AccessDenied => "Access denied to UEFI variable",
            UefiError::WriteProtected => "Variable is write protected",
            UefiError::SecurityViolation => "Security policy violation",
            UefiError::OutOfResources => "Out of resources",
            UefiError::InvalidParameter { .. } => "Invalid parameter",
            UefiError::SignatureListParseError { .. } => "Failed to parse signature list",
            UefiError::HashNotInDatabase => "Hash not found in signature database",
            UefiError::HashRevoked => "Hash found in revocation database",
            UefiError::AllocationFailed { .. } => "Memory allocation failed",
            UefiError::NullPointer { .. } => "Null pointer encountered",
            UefiError::Timeout { .. } => "Operation timed out",
            UefiError::UnsupportedRevision { .. } => "Table revision not supported",
            UefiError::ProtocolNotFound { .. } => "Protocol not found",
            UefiError::VariableNameTooLong { .. } => "Variable name too long",
            UefiError::VariableDataTooLarge { .. } => "Variable data too large",
        }
    }

    pub fn from_efi_status(efi_status: u64) -> Option<Self> {
        match status::code(efi_status) {
            status::EFI_SUCCESS => None,
            status::EFI_NOT_FOUND => Some(UefiError::VariableNotFound { name: "unknown" }),
            status::EFI_ACCESS_DENIED => Some(UefiError::AccessDenied),
            status::EFI_WRITE_PROTECTED => Some(UefiError::WriteProtected),
            status::EFI_SECURITY_VIOLATION => Some(UefiError::SecurityViolation),
            status::EFI_OUT_OF_RESOURCES => Some(UefiError::OutOfResources),
            status::EFI_INVALID_PARAMETER => Some(UefiError::InvalidParameter { param: "unknown" }),
            status::EFI_BUFFER_TOO_SMALL => {
                Some(UefiError::BufferTooSmall { required: 0, provided: 0 })
            }
            status::EFI_TIMEOUT => Some(UefiError::Timeout { operation: "unknown" }),
            status::EFI_UNSUPPORTED => Some(UefiError::RuntimeServicesNotAvailable),
            status::EFI_DEVICE_ERROR => Some(UefiError::VariableReadFailed { status: efi_status }),
            _ => Some(UefiError::VariableReadFailed { status: efi_status }),
        }
    }

    pub const fn is_recoverable(&self) -> bool {
        matches!(
            self,
            UefiError::NotInitialized
                | UefiError::BufferTooSmall { .. }
                | UefiError::Timeout { .. }
                | UefiError::OutOfResources
        )
    }

    pub const fn is_security_error(&self) -> bool {
        matches!(
            self,
            UefiError::SecureBootFailed
                | UefiError::NotInSetupMode
                | UefiError::AccessDenied
                | UefiError::WriteProtected
                | UefiError::SecurityViolation
                | UefiError::HashRevoked
        )
    }
}
