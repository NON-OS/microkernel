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

//! The lab probe's packets and what it reads back, pure: a TCP SYN from the
//! lab card's address, and a captured frame read as the answer to one (an
//! open port answers SYN-ACK, a closed one RST) or as traffic from outside
//! the lab. net_raw_proofs mounts this file.

use nonos_raw_packet::{ipv4, tcp};

/// The source port every probe goes from.
pub const SOURCE_PORT: u16 = 40_000;

/// A SYN from `src` to `dst`:`port`, whole and checksummed, into `out`.
pub fn syn(out: &mut [u8], src: [u8; 4], dst: [u8; 4], port: u16, seq: u32) -> Option<usize> {
    let h = ipv4::write(
        out,
        port.wrapping_add(seq as u16),
        64,
        ipv4::PROTO_TCP,
        src,
        dst,
        tcp::MIN_HEADER,
    )?;
    let bare = tcp::Bare {
        src,
        dst,
        src_port: SOURCE_PORT,
        dst_port: port,
        seq,
        ack: 0,
        flags: tcp::SYN,
        window: 1024,
    };
    Some(h + tcp::write(out.get_mut(h..)?, &bare)?)
}

mod seen;
pub use seen::{seen, Seen};
