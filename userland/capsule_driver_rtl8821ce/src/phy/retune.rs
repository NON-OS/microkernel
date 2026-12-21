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

//! Retuning the RF synthesizer to a channel: register 0x18 programmed from
//! `channel::rf18_value`, the band's LUT bits set, and the crystal doubler
//! reloaded.

use super::channel::{rf18_value, Bw};
use super::rf;
use crate::regs::Mmio;

// RF register numbers used to retune the synthesizer (rtw8821c.h).
const RF_REG18: u8 = 0x18; // band/channel/synthesizer/bandwidth
const RF_LUTDBG: u8 = 0xDF;
const RF_XTALX2: u8 = 0xB8;
const RF_LUT_2G: u8 = 0x64;
const RF_LUTDBG_BIT6: u32 = 1 << 6;
const RF_LUT_2G_MASK: u32 = 0xF;
const RF_XTALX2_BIT19: u32 = 1 << 19;

/// Retune the RF synthesizer to `channel` at `bw`: program register 0x18, set the
/// band-specific LUT debug bit (and the 2G LUT), then toggle the crystal-doubler
/// reload bit. This is the RF-register half of rtw88 `rtw8821c_set_channel_rf`;
/// the antenna front-end switch (a baseband program) is its companion. The
/// register program is checked against a modeled device in `rtl8821ce_proofs`.
pub fn set_rf<M: Mmio>(mmio: &M, channel: u8, bw: Bw) {
    let rf18 = rf::read_a(mmio, RF_REG18);
    let value = rf18_value(channel, bw, rf18);

    if channel <= 14 {
        rf::write_masked_a(mmio, RF_LUTDBG, RF_LUTDBG_BIT6, 1);
        rf::write_masked_a(mmio, RF_LUT_2G, RF_LUT_2G_MASK, 0xF);
    } else {
        rf::write_masked_a(mmio, RF_LUTDBG, RF_LUTDBG_BIT6, 0);
    }

    rf::write_a(mmio, RF_REG18, value);

    // Reload the crystal doubler: drop then raise the reload bit.
    rf::write_masked_a(mmio, RF_XTALX2, RF_XTALX2_BIT19, 0);
    rf::write_masked_a(mmio, RF_XTALX2, RF_XTALX2_BIT19, 1);
}
