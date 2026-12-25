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

//! Which volume refusals are no disk. A write to the data volume reaches
//! the disk through the crypto layer, which answers a disk that is not
//! there, not ready, or stale as one DeviceUnavailable; it is no disk when
//! the block layer has said the kept disk stopped answering
//! (block_device::gone_rule), and stays EIO otherwise. A filesystem request
//! the disk answered as no disk is no disk whatever was said. Pure, so
//! kernel_proofs holds it.

/// How a volume request ended, as far as the disk going away matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The disk answered as no disk (BlockDeviceError::Dead).
    Dead,
    /// The crypto layer reached no disk (CryptoBlockError::DeviceUnavailable).
    Unavailable,
    /// Anything else.
    Other,
}

/// Whether a refusal of `cause` is no disk, with `gone` whether the block
/// layer has said the kept disk stopped answering.
pub const fn no_disk(cause: Cause, gone: bool) -> bool {
    match cause {
        Cause::Dead => true,
        Cause::Unavailable => gone,
        Cause::Other => false,
    }
}
