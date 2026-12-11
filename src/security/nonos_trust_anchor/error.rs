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

//! `TrustAnchorDecodeError`: why a trust anchor policy blob failed to
//! decode (truncation, trailing bytes, version, counts, key lengths,
//! validity window, algorithm).

use crate::crypto::asymmetric::alg_id::AlgIdError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustAnchorDecodeError {
    UnexpectedEof,
    TrailingBytes,
    SchemaVersion,
    KeyCount,
    UnknownAlgorithm(u8),
    PubkeyLen { expected: usize, got: usize },
    ValidityWindow,
    RevokedCertSerialCount,
    RevokedNonosIdCount,
    RevokedPublisherKeyIdCount,
    Alg(AlgIdError),
}

impl From<AlgIdError> for TrustAnchorDecodeError {
    fn from(e: AlgIdError) -> Self {
        Self::Alg(e)
    }
}
