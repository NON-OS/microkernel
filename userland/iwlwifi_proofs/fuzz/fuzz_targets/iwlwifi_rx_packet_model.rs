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

//! The packets the documented reading finds in one receive buffer
//! (`iwl_pcie_rx_handle_rb`), for `iwlwifi_rx_model`.

use iwlwifi_proofs::gen3::csr::CsrLayout;
use iwlwifi_proofs::gen3::plan::RB_SIZE;

use super::model::{word, Seen};

const FRAME_INVALID: u32 = 0x5555_0000;

/// The packets in one buffer: the first alone from AX210 on; on a
/// 22000-family part each on a 64-byte boundary until one does not parse
/// or the next would start past the buffer, a frame notification
/// version 1 descriptor read as version 3.
pub fn packets(csr: CsrLayout, rb: &[u8]) -> Vec<Seen> {
    if csr != CsrLayout::Gen2 {
        return packet(rb).into_iter().collect();
    }
    let (mut off, mut all) = (0, Vec::new());
    while off + 8 < RB_SIZE {
        let Some(Seen(cmd, group, seq, payload)) = packet(&rb[off..]) else { break };
        off += (8 + payload.len()).next_multiple_of(64);
        if off > RB_SIZE {
            break;
        }
        if cmd != 0xC1 || group > 1 || seq & 0x8000 == 0 {
            all.push(Seen(cmd, group, seq, payload));
        } else if payload.len() >= 48 {
            let v3 = [&payload[..20], &[0; 16], &payload[28..48], &[0; 8], &payload[48..]].concat();
            all.push(Seen(cmd, group, seq, v3));
        }
    }
    all
}

/// `iwl_rx_packet` at the start of `rb`: the length word counts the command
/// header and payload; the end marker, a packet shorter than its header or
/// longer than the buffer is none.
fn packet(rb: &[u8]) -> Option<Seen> {
    let w = word(rb, 0)?;
    let total = (w & 0x3FFF) as usize + 4;
    if w == FRAME_INVALID || total < 8 || total > rb.len() {
        return None;
    }
    Some(Seen(rb[4], rb[5], u16::from_le_bytes([rb[6], rb[7]]), rb[8..total].to_vec()))
}
