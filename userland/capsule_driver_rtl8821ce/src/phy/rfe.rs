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

//! The board's RF front end: which options it ships with, whether the
//! antenna is shared with Bluetooth, and the switch that routes it into the
//! receive low-noise amplifier.

use super::bits::{mask, set};
use super::rxpath::{REG_ENRXCCA, REG_ENTXCCK};
use crate::regs::Mmio;

const REG_RFECTL: usize = 0x0CB8;
const REG_DMEM_CTRL: usize = 0x1080;
const REG_SYS_CTRL: usize = 0x0000;

// Route the antenna into the receive low-noise amplifier. WiFi-only (WLG) unless
// the board shares the antenna with Bluetooth (BTG).
pub(super) fn switch_rf<M: Mmio>(mmio: &M, rfe_btg: bool) {
    set(mmio, REG_DMEM_CTRL, 1 << 16);
    set(mmio, REG_SYS_CTRL, 1 << 26);
    let mut reg = mmio.read32(REG_RFECTL);
    if rfe_btg {
        reg |= 1 << 16;
        reg &= !((1 << 18) | (1 << 20) | (1 << 22) | (1 << 21) | (1 << 23));
        mask(mmio, REG_ENRXCCA, 0x00FF_0000, 0x0E);
        mask(mmio, REG_ENTXCCK, 0x0000_FFFF, 0xFC84);
    } else {
        reg |= (1 << 20) | (1 << 22) | (1 << 21);
        reg &= !((1 << 16) | (1 << 18) | (1 << 23));
        mask(mmio, REG_ENRXCCA, 0x00FF_0000, 0x12);
        mask(mmio, REG_ENTXCCK, 0x0000_FFFF, 0x7532);
    }
    mmio.write32(REG_RFECTL, reg);
}

/// Whether the board routes the antenna through the Bluetooth-shared path. rtw88
/// reads this from the RF front-end option in the efuse; these are the options
/// that select the shared path, everything else is WiFi-only.
pub fn rfe_is_btg(rfe_option: u8) -> bool {
    matches!(rfe_option & 0x1F, 2 | 4 | 7 | 0x0A | 0x0C | 0x0F)
}

/// Whether this is a front-end the 8821c actually ships with. rtw88 keeps a table
/// per option and refuses one it has no entry for. 0x1F in particular is what an
/// erased or unreadable efuse yields, and driving the RF from it programs the
/// chip for hardware that is not on this board.
pub fn rfe_is_supported(rfe_option: u8) -> bool {
    matches!(rfe_option & 0x1F, 0..=7 | 0x0A | 0x0C | 0x0F)
}
