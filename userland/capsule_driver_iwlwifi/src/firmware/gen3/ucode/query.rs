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

//! What the driver asks of a parsed image: its capability and API bits, the
//! version it reports for a command or notification, and its antennas.

use super::words::test;
use super::Ucode;

/// A version the table marks as not reported (`IWL_FW_CMD_VER_UNKNOWN`).
const VER_UNKNOWN: u8 = 99;
/// Legacy commands sent with the wide header are listed under `LONG_GROUP`.
const LONG_GROUP: u8 = 1;

impl<'a> Ucode<'a> {
    /// Whether capability `bit` (`IWL_UCODE_TLV_CAPA_*`) is set.
    pub fn capa(&self, bit: u32) -> bool {
        test(&self.capa, bit)
    }

    /// Whether API flag `bit` (`IWL_UCODE_TLV_API_*`) is set.
    pub fn api(&self, bit: u32) -> bool {
        test(&self.api, bit)
    }

    /// The command version the firmware reports for `cmd` in `group`, or
    /// `None` when it does not say (Linux then uses the caller's default).
    /// Legacy commands (group 0) are listed under `LONG_GROUP`, as
    /// `iwl_fw_lookup_cmd_ver` maps them.
    pub fn cmd_version(&self, group: u8, cmd: u8) -> Option<u8> {
        let group = if group == 0 { LONG_GROUP } else { group };
        self.lookup(group, cmd).map(|e| e[2]).filter(|&v| v != VER_UNKNOWN)
    }

    /// The notification version for `cmd` in `group`, looked up in exactly
    /// that group (`iwl_fw_lookup_notif_ver` does not remap).
    pub fn notif_version(&self, group: u8, cmd: u8) -> Option<u8> {
        self.lookup(group, cmd).map(|e| e[3]).filter(|&v| v != VER_UNKNOWN)
    }

    /// Valid transmit antennas (`FW_PHY_CFG_TX_CHAIN`, bits 16-19).
    pub fn valid_tx_ant(&self) -> u8 {
        ((self.phy_config >> 16) & 0xF) as u8
    }

    /// Valid receive antennas (`FW_PHY_CFG_RX_CHAIN`, bits 20-23).
    pub fn valid_rx_ant(&self) -> u8 {
        ((self.phy_config >> 20) & 0xF) as u8
    }

    // The table entry `[cmd][group][cmd_ver][notif_ver]`.
    fn lookup(&self, group: u8, cmd: u8) -> Option<&'a [u8]> {
        self.cmd_versions.chunks_exact(4).find(|e| e[0] == cmd && e[1] == group)
    }
}
