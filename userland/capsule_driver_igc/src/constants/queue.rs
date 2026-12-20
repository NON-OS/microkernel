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

//! Ring and buffer sizes. Both advanced descriptor formats are 16 bytes
//! (union igc_adv_rx_desc, union igc_adv_tx_desc). RDLEN and TDLEN must be
//! a multiple of 128 bytes; 128 descriptors are 2048.

pub const DESC_BYTES: usize = 16;

/*
 * The stack polls a busy driver every 2 ms. At 2.5 Gb/s of full frames,
 * 1538 bytes each on the wire, 32 descriptors fill in 0.16 ms and the rest
 * of the gap was dropped; 128 hold about 0.63 ms, still short of the gap,
 * which only a stack that drains the ring closes. Their pool, 128 of 2 KiB,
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

/// IGC_RXBUFFER_2048, the size SRRCTL.BSIZEPKT is programmed with.
pub const RX_BUFFER_LEN: usize = 2048;
pub const TX_BUFFER_LEN: usize = 2048;

pub const RX_BUFFER_POOL_BYTES: usize = RX_DESC_COUNT * RX_BUFFER_LEN;
pub const TX_BUFFER_POOL_BYTES: usize = TX_DESC_COUNT * TX_BUFFER_LEN;

// Each pool fits one grant the broker allows, and the ring index is a u16.
const _: () = assert!(RX_BUFFER_POOL_BYTES <= NETWORK_GRANT_BYTES);
const _: () = assert!(TX_BUFFER_POOL_BYTES <= NETWORK_GRANT_BYTES);
const _: () = assert!(RX_DESC_COUNT <= u16::MAX as usize && TX_DESC_COUNT <= u16::MAX as usize);

const _: () = assert!(RX_RING_BYTES.is_multiple_of(128) && TX_RING_BYTES.is_multiple_of(128));
