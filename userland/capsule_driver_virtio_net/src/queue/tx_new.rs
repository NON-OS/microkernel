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

//! A transmit queue built empty over its ring and buffers, and the same
//! queue for a transport with the longer header.

use nonos_virtio::Mmio;

use super::tx_queue::TxQueue;
use crate::constants::{TX_BUFFER_LEN, TX_QUEUE_SIZE, VIRTIO_NET_HDR_LEN};

impl TxQueue {
    /// At most TX_QUEUE_SIZE buffers, whatever the count asked for.
    pub fn new(ring: Mmio, bufs: Mmio, buf_phys: u64, buf_count: u16) -> Self {
        Self {
            ring,
            bufs,
            buf_phys,
            buf_len: TX_BUFFER_LEN,
            buf_count: core::cmp::min(buf_count, TX_QUEUE_SIZE),
            next_avail: 0,
            last_used: 0,
            in_flight: 0,
            full_since: None,
            completed: false,
            hdr_len: VIRTIO_NET_HDR_LEN,
        }
    }

    /// The same queue, for a transport whose header is `hdr_len` bytes.
    pub fn with_hdr_len(self, hdr_len: usize) -> Self {
        Self { hdr_len, ..self }
    }

    pub const fn queue_size() -> u16 {
        TX_QUEUE_SIZE
    }
}
