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

//! `Ns16550`: a 16550 or mini-UART over a strided register file.

use super::super::regs::Regs;

/// A 16550, or the mini-UART: the same transmit and receive registers at a
/// four-byte stride, so only `init` tells them apart.
pub(crate) struct Ns16550 {
    pub(super) regs: Regs,
}

impl Ns16550 {
    pub(crate) fn new(regs: Regs) -> Self {
        Self { regs }
    }
}
