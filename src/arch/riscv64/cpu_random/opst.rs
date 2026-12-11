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

//! One `seed` read, decoded: its status and its 16 bits. Pure, held in
//! kernel_proofs for every status and value.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opst {
    /// 00: the source is testing itself.
    Bist,
    /// 01: not enough entropy yet.
    Wait,
    /// 10: bits 15:0 hold 16 bits of entropy.
    Es16,
    /// 11: the source has failed.
    Dead,
}

/// The status, and bits 15:0, which mean something only with Es16; the
/// other bits of the read are reserved and ignored.
pub fn word(v: u64) -> (Opst, u16) {
    let opst = match (v >> 30) & 0b11 {
        0b00 => Opst::Bist,
        0b01 => Opst::Wait,
        0b10 => Opst::Es16,
        _ => Opst::Dead,
    };
    (opst, (v & 0xFFFF) as u16)
}
