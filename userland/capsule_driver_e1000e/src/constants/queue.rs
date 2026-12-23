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

//! The receive and transmit rings: descriptor size and count, ring and
//! buffer pool bytes, and the checks that the pool fits one DMA grant and
//! a frame fits one buffer.

pub const DESC_BYTES: usize = 16;

/*
 * The stack polls a busy driver every 2 ms. At 1 Gb/s of full frames, 1538
 * bytes each on the wire, 32 descriptors fill in 0.4 ms and the rest of the
 * gap was dropped; 128 hold about 1.6 ms. Their buffer pool, 128 of 2 KiB,
 * is the whole of one network-class DMA grant (64 pages, the ceiling in
 * src/hardware/broker/dma/limits.rs), so a larger ring needs that ceiling
 * raised first.
 */
pub const RX_DESC_COUNT: usize = 128;
pub const TX_DESC_COUNT: usize = 128;

/// The broker's DMA ceiling for one network-class grant, 64 pages of 4 KiB.
const NETWORK_GRANT_BYTES: usize = 64 * 4096;

pub const RX_RING_BYTES: usize = RX_DESC_COUNT * DESC_BYTES;
pub const TX_RING_BYTES: usize = TX_DESC_COUNT * DESC_BYTES;

pub const RX_BUFFER_LEN: usize = 2048;
pub const TX_BUFFER_LEN: usize = 2048;

pub const RX_BUFFER_POOL_BYTES: usize = RX_DESC_COUNT * RX_BUFFER_LEN;
pub const TX_BUFFER_POOL_BYTES: usize = TX_DESC_COUNT * TX_BUFFER_LEN;

// RDLEN and TDLEN take whole 128-byte blocks (their register entries), the
// ring index is a u16, and each pool fits one grant the broker allows.
const _: () = assert!(RX_RING_BYTES.is_multiple_of(128) && TX_RING_BYTES.is_multiple_of(128));
const _: () = assert!(RX_DESC_COUNT <= u16::MAX as usize && TX_DESC_COUNT <= u16::MAX as usize);
const _: () = assert!(RX_BUFFER_POOL_BYTES <= NETWORK_GRANT_BYTES);
const _: () = assert!(TX_BUFFER_POOL_BYTES <= NETWORK_GRANT_BYTES);
// A frame the RX path hands up is copied out of one slot (rx_consume,
// rx_batch), so the largest it reports must fit a slot.
const _: () = assert!(super::frame::MAX_ETHERNET_FRAME <= RX_BUFFER_LEN);

/// E1000_RXD_STAT_DD and _EOP (defines.h), the status byte of a legacy
/// receive descriptor.
pub const RX_STATUS_DD: u8 = 1 << 0;
pub const RX_STATUS_EOP: u8 = 1 << 1;

/// E1000_TXD_CMD_EOP, _IFCS, _RS and E1000_TXD_STAT_DD (defines.h), shifted
/// down to the command and status bytes of a legacy transmit descriptor.
pub const TX_CMD_EOP: u8 = 1 << 0;
pub const TX_CMD_IFCS: u8 = 1 << 1;
pub const TX_CMD_RS: u8 = 1 << 3;
pub const TX_STATUS_DD: u8 = 1 << 0;
