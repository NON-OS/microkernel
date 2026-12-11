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

//! The documented reading of a frame notification (Linux v6.12 mvm/rxmq.c
//! `iwl_mvm_rx_mpdu_mq`, `iwl_mvm_rx_crypto`, `iwl_mvm_create_skb`) that
//! iwlwifi_rx holds both readers to. The 64-byte `iwl_rx_mpdu_desc` comes
//! first; its `mpdu_len` (offset 0) bounds the frame after it, which must
//! lie inside the payload. Bad CRC or FIFO overrun (status bits 0 and 1
//! clear) is dropped. The 2-byte pad (`mac_flags2` bit 5) after the header,
//! and after the CCMP header of a decrypted frame, is removed, and the MIC and
//! CRC bytes (`mac_flags1` bits 4 to 7, in 2-byte units) cut when there are
//! more bytes than that. The 802.11 header length is 24, 30 with four
//! addresses, 2 more for QoS data and 4 more with HT control.

use iwlwifi_proofs::gen3::rx_data::RxMpdu;
use iwlwifi_proofs::gen3::rx_frame::RxFrame;

const DESC: usize = 64;
const MGMT_HDR: usize = 24;
const CCMP_HDR: usize = 8;

/// The frame the descriptor bounds, its status, and its length once the
/// pad and the MIC and CRC are taken off, with the length of the pad.
fn mpdu(p: &[u8]) -> Option<(&[u8], u32, usize, usize)> {
    if p.len() < DESC {
        return None;
    }
    let status = u32::from_le_bytes([p[12], p[13], p[14], p[15]]);
    let raw = p.get(DESC..DESC + usize::from(u16::from_le_bytes([p[0], p[1]])))?;
    if status & 3 != 3 {
        return None;
    }
    let pad = if p[3] & 0x20 != 0 { 2 } else { 0 };
    let mut len = raw.len().checked_sub(pad)?;
    let mic_crc = usize::from(p[2] >> 4) * 2;
    if len > mic_crc {
        len -= mic_crc;
    }
    Some((raw, status, len, pad))
}

/// The frame with `keep` header bytes, the pad after them dropped.
fn cut(raw: &[u8], keep: usize, pad: usize, len: usize) -> Option<Vec<u8>> {
    if len < keep {
        return None;
    }
    Some([&raw[..keep], &raw[keep + pad..pad + len]].concat())
}

fn header_len(raw: &[u8]) -> Option<usize> {
    let fc = u16::from_le_bytes([*raw.first()?, *raw.get(1)?]);
    let mut len = if fc & 0x0300 == 0x0300 { 30 } else { 24 };
    if (fc >> 2) & 3 == 2 && (fc >> 4) & 0x8 != 0 {
        len += if fc & 0x8000 != 0 { 6 } else { 2 };
    }
    (raw.len() >= len).then_some(len)
}

/// What `rx_data::parse` owes: any frame but a control one; a protected one
/// counts as decrypted only with CCM and MIC_OK, keeping its CCMP header,
/// is passed on as it came with no key (SEC_NONE, SEC_UNKNOWN), and is
/// dropped under any other cipher.
pub fn data(p: &[u8]) -> Option<RxMpdu> {
    let (raw, status, len, pad) = mpdu(p)?;
    let hdr = header_len(raw)?;
    let fc = u16::from_le_bytes([raw[0], raw[1]]);
    if (fc >> 2) & 3 == 1 {
        return None;
    }
    let decrypted = fc & 0x4000 != 0
        && match (status >> 8) & 7 {
            2 if status & 0x40 != 0 => true,
            0 | 7 => false,
            _ => return None,
        };
    let keep = hdr + if decrypted { CCMP_HDR } else { 0 };
    Some(RxMpdu { frame: cut(raw, keep, pad, len)?, decrypted })
}

/// What `rx_frame::parse` owes: a management frame only, at least its
/// header long, with the channel at offset 42 and the signal the weaker of
/// the two energies at 40 and 41 (0 when neither was measured).
pub fn frame(p: &[u8]) -> Option<RxFrame> {
    let (raw, _, len, pad) = mpdu(p)?;
    if raw.len() < MGMT_HDR || raw[0] & 0x0C != 0 {
        return None;
    }
    let frame = cut(raw, MGMT_HDR, pad, len)?;
    let (a, b) = (i32::from(p[40]), i32::from(p[41]));
    let energy = match (a, b) {
        (0, e) | (e, 0) => e,
        (a, b) => a.min(b),
    };
    Some(RxFrame { frame, channel: p[42], signal: (-energy).clamp(-128, 0) as i8 })
}
