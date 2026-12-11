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

//! `UartKind`: the UART register sets the kernel drives, PL011, 16550, the
//! BCM2835 mini UART and Apple Samsung S5L-style UART.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UartKind {
    Pl011,
    Ns16550,
    /// The BCM2835 auxiliary "mini" UART, the default console of the Pi: a 16550
    /// register set at a four-byte stride with its own baud register.
    MiniUart,
    /// The console of Apple silicon, a Samsung S5L-style UART: 32-bit registers,
    /// its line set up by iBoot before the kernel runs.
    Samsung,
}
