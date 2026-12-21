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

//! The receive and transmit rings: descriptor count and size, buffer
//! size, and the checks that the pool fits one DMA grant.

/*
 * The stack polls a busy driver every 2 ms. At 1 Gb/s of full frames, 1538
 * bytes each on the wire, 16 descriptors fill in 0.2 ms and the rest of the
 * gap was dropped; 128 hold about 1.6 ms (0.63 ms on a 2.5 Gb/s 8125). Their
 * buffer pool, 128 of 2 KiB, is the whole of one network-class DMA grant (64
 * pages, the ceiling in src/hardware/broker/dma/limits.rs), so a larger ring
 * needs that ceiling raised first.
 */
pub const RX_DESC_COUNT: usize = 128;
pub const TX_DESC_COUNT: usize = 128;
pub const BUFFER_SIZE: usize = 2048;
pub const DESC_BYTES: usize = 16;
pub const RX_RING_BYTES: usize = RX_DESC_COUNT * DESC_BYTES;
pub const TX_RING_BYTES: usize = TX_DESC_COUNT * DESC_BYTES;
pub const RX_BUFFER_BYTES: usize = RX_DESC_COUNT * BUFFER_SIZE;
pub const TX_BUFFER_BYTES: usize = TX_DESC_COUNT * BUFFER_SIZE;

/// The broker's DMA ceiling for one network-class grant, 64 pages of 4 KiB.
const NETWORK_GRANT_BYTES: usize = 64 * 4096;

// The C+ rings take at most 1024 descriptors, the index is a u16, and each
// buffer pool fits one grant the broker allows.
const _: () = assert!(RX_DESC_COUNT <= 1024 && TX_DESC_COUNT <= 1024);
const _: () = assert!(RX_BUFFER_BYTES <= NETWORK_GRANT_BYTES);
const _: () = assert!(TX_BUFFER_BYTES <= NETWORK_GRANT_BYTES);

/// The next transmit slot still the part's this long with the link up is a
/// hung transmitter: Linux r8169's RTL8169_TX_TIMEOUT, 6 seconds.
pub const TX_HANG_MS: u64 = 6000;
