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

//! The kernel side of the virtio-blk capsule protocol: codec, header and op
//! codes, re-exporting the encoder, decoder, sector size and payload cap.

mod codec;
mod header;
mod ops;

pub(super) use codec::{decode_response, encode_request};
pub(super) use header::{MAX_RW_PAYLOAD_BYTES, SECTOR_SIZE};
pub(super) use ops::{
    OP_CAPACITY, OP_FLUSH, OP_HEALTHCHECK, OP_READ_BLOCKS, OP_SERIAL, OP_WRITE_BLOCKS,
};
