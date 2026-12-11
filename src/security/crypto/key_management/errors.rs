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

//! `KeyError`, the key store failure cases (init, missing, expired,
//! inactive, type, length, usage, permission, export, derivation, master
//! key, duplicate, crypto, audit), and `KeyResult`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    NotInitialized,
    KeyNotFound,
    KeyExpired,
    KeyInactive,
    InvalidKeyType,
    InvalidKeyLength,
    UsageNotAllowed,
    PermissionDenied,
    ExportNotAllowed,
    DerivationFailed,
    NoMasterKey,
    KeyExists,
    CryptoError,
    AuditFailed,
}

pub type KeyResult<T> = Result<T, KeyError>;
