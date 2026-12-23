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

//! Stopping a function's DMA: Bus Master cleared, then read back. Only a
//! read that shows it clear counts as stopped; a write that did not take,
//! a register that will not read, or a function that ignores the bit is
//! not stopped, and the pass blocks it instead.

/// The Command register's Bus Master Enable bit.
pub const BUS_MASTER: u16 = 1 << 2;

/// A function's Command register.
pub trait Command {
    /// Clear `bits`, as one read-modify-write.
    fn clear(&mut self, bits: u16);
    fn read(&self) -> Option<u16>;
}

pub fn stop<C: Command>(c: &mut C) -> bool {
    c.clear(BUS_MASTER);
    c.read().is_some_and(|v| v & BUS_MASTER == 0)
}
