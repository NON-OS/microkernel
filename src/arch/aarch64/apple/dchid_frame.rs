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

//! The packets the HID transport of MTP sends over a DockChannel
//! (dockchannel.rs), as Asahi Linux frames them (AsahiLinux/linux at
//! 201be96, drivers/hid/dockchannel-hid/dockchannel-hid.c). A packet is an
//! 8-byte header (header length 8, channel, body length le16, sequence,
//! interface, two bytes of padding), the body, and a little-endian word
//! that makes the sum of every word of the packet 0xffffffff.
//!
//! Nothing received is trusted: a header of another length, a body not
//! whole words, an interface past 15, a short packet or a wrong sum is
//! refused. A command carries a sub-header (flags, a byte, the message
//! length le16, a return code le32) and its message padded to words.

pub const HDR_LEN: usize = 8;
pub const SUB_LEN: usize = 8;
/// Interfaces MTP may name.
pub const IFACES: u8 = 16;
pub const CHANNEL_CMD: u8 = 0x11;
pub const CHANNEL_REPORT: u8 = 0x12;
const SUM: u32 = 0xffff_ffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    HeaderLength(u8),
    /// A body that is not whole words.
    Length(u16),
    Interface(u8),
    Short,
    Checksum(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packet<'a> {
    pub channel: u8,
    pub seq: u8,
    pub iface: u8,
    pub body: &'a [u8],
}

fn words(bytes: &[u8]) -> u32 {
    bytes
        .chunks_exact(4)
        .fold(0u32, |s, w| s.wrapping_add(u32::from_le_bytes([w[0], w[1], w[2], w[3]])))
}

/// How many bytes follow a received header: its body and the checksum.
pub fn rest_len(hdr: &[u8; HDR_LEN]) -> Result<usize, FrameError> {
    if usize::from(hdr[0]) != HDR_LEN {
        return Err(FrameError::HeaderLength(hdr[0]));
    }
    let length = u16::from_le_bytes([hdr[2], hdr[3]]);
    if !length.is_multiple_of(4) {
        return Err(FrameError::Length(length));
    }
    if hdr[5] >= IFACES {
        return Err(FrameError::Interface(hdr[5]));
    }
    Ok(usize::from(length) + 4)
}

/// A received packet, header first, checked whole.
pub fn decode(packet: &[u8]) -> Result<Packet<'_>, FrameError> {
    let hdr: &[u8; HDR_LEN] = packet
        .get(..HDR_LEN)
        .ok_or(FrameError::Short)?
        .try_into()
        .map_err(|_| FrameError::Short)?;
    let rest = rest_len(hdr)?;
    let whole = packet.get(..HDR_LEN + rest).ok_or(FrameError::Short)?;
    let sum = words(whole);
    if sum != SUM {
        return Err(FrameError::Checksum(sum));
    }
    let body = &whole[HDR_LEN..whole.len() - 4];
    Ok(Packet { channel: hdr[1], seq: hdr[4], iface: hdr[5], body })
}

/// A command to interface `iface`: its packet in `out`, and how long it is,
/// or None if it does not fit `out` or the length of a body.
pub fn encode_cmd(seq: u8, iface: u8, flags: u8, msg: &[u8], out: &mut [u8]) -> Option<usize> {
    let padded = msg.len().checked_next_multiple_of(4)?;
    let length = u16::try_from(padded + SUB_LEN).ok()?;
    let total = HDR_LEN + usize::from(length) + 4;
    let out = out.get_mut(..total)?;
    out.fill(0);
    out[..HDR_LEN].copy_from_slice(&[
        HDR_LEN as u8,
        CHANNEL_CMD,
        length as u8,
        (length >> 8) as u8,
        seq,
        iface,
        0,
        0,
    ]);
    let sub = HDR_LEN;
    out[sub] = flags;
    out[sub + 2..sub + 4].copy_from_slice(&u16::try_from(msg.len()).ok()?.to_le_bytes());
    out[sub + SUB_LEN..sub + SUB_LEN + msg.len()].copy_from_slice(msg);
    let sum = SUM.wrapping_sub(words(&out[..total - 4]));
    out[total - 4..].copy_from_slice(&sum.to_le_bytes());
    Some(total)
}

/// A command reply sub-header: flags, the length of what follows it, and
/// the return code; None if the body is shorter than the length it says.
pub fn sub_header(body: &[u8]) -> Option<(u8, &[u8], u32)> {
    let sub = body.get(..SUB_LEN)?;
    let len = usize::from(u16::from_le_bytes([sub[2], sub[3]]));
    let retcode = u32::from_le_bytes([sub[4], sub[5], sub[6], sub[7]]);
    Some((sub[0], body.get(SUB_LEN..SUB_LEN + len)?, retcode))
}
