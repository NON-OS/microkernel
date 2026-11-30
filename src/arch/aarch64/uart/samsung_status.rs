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

//! What the Samsung S5L-style UART on Apple silicon says through UTRSTAT,
//! and where its registers are. Offsets and bits are those of Linux's
//! samsung_tty and m1n1's uart.c; none of their code is used. Only decides;
//! `samsung.rs` reads and writes.

/// Transmit/receive status.
pub(super) const UTRSTAT: u64 = 0x10;
/// Transmit holding register.
pub(super) const UTXH: u64 = 0x20;
/// Receive buffer register.
pub(super) const URXH: u64 = 0x24;

/// UTRSTAT: a received byte is waiting in URXH.
pub(super) const UTRSTAT_RXDR: u32 = 1 << 0;
/// UTRSTAT: the transmit holding register can take a byte.
pub(super) const UTRSTAT_TXBE: u32 = 1 << 1;

/// Whether a byte written to UTXH now would be taken.
pub(super) fn tx_ready(utrstat: u32) -> bool {
    utrstat & UTRSTAT_TXBE != 0
}

/// Whether URXH holds a byte to read.
pub(super) fn rx_ready(utrstat: u32) -> bool {
    utrstat & UTRSTAT_RXDR != 0
}
