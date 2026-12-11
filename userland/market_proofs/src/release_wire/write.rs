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

//! The release bytes the market capsule writes, for the proofs to read back.

pub fn encode(rel: &nonos_marketplace_abi::CapsuleRelease) -> alloc::vec::Vec<u8> {
    try_encode(rel).expect("a test release fits the wire")
}

/// None where the market replies that the release does not fit the wire.
pub fn try_encode(rel: &nonos_marketplace_abi::CapsuleRelease) -> Option<alloc::vec::Vec<u8>> {
    super::encode_release::encode_release(rel)
}
