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

//! RTKit endpoints past management (rtkit.rs): the buffers the
//! crash log, syslog, I/O report and OS log endpoints ask the application
//! processor for, the syslog set-up and entries, the I/O report messages
//! that must be echoed, and the endpoint map the handshake builds. Pure, as
//! rtkit.rs. The fields are those of Linux driver
//! (drivers/soc/apple/rtkit.c and rtkit-internal.h, torvalds/linux master).

use super::rtkit::{ep, Message};

/// The buffer unit a request counts in.
pub const PAGE: u64 = 4096;
/// The widest device address a buffer request or reply carries (43:0).
pub const IOVA_LIMIT: u64 = 1 << 44;
/// The fields of the OS log: its type in 63:56, a size in bytes in 55:36,
/// and a device address in pages in 35:0.
const OSLOG_SIZE_LIMIT: u64 = 1 << 20;
const OSLOG_PAGES_LIMIT: u64 = 1 << 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// The crash log, syslog or I/O report endpoint wants `pages` of 4 KiB
    /// at a device address; zero means the application processor chooses.
    BufferRequest {
        pages: u8,
        iova: u64,
    },
    /// The OS log endpoint wants `bytes` at a device address.
    OslogBufferRequest {
        bytes: u32,
        iova: u64,
    },
    /// The syslog has `entries` entries, each `entry_size(msg_size)` long.
    SyslogInit {
        entries: u8,
        msg_size: u8,
    },
    /// Entry `index` of the syslog buffer is ready.
    SyslogEntry {
        index: u8,
    },
    /// An I/O report message of type 0x8 or 0xc: it must be sent back as
    /// it came, or the coprocessor hangs.
    Echo,
    Other(u8),
}

/// The length of a syslog entry: 0x20 bytes of header and context, then the
/// message.
pub const fn entry_size(msg_size: u8) -> usize {
    0x20 + msg_size as usize
}

/// A message from one of the endpoints past management of RTKit, or None for
/// management or the endpoint of an application.
pub fn system(m: Message) -> Option<System> {
    if m.endpoint == ep::MGMT || m.endpoint >= ep::APP_FIRST {
        return None;
    }
    let p = m.payload;
    if m.endpoint == ep::OSLOG {
        return Some(match (p >> 56) as u8 {
            1 => System::OslogBufferRequest {
                bytes: ((p >> 36) & (OSLOG_SIZE_LIMIT - 1)) as u32,
                iova: (p & (OSLOG_PAGES_LIMIT - 1)) * PAGE,
            },
            k => System::Other(k),
        });
    }
    let kind = ((p >> 52) & 0xff) as u8;
    Some(match (m.endpoint, kind) {
        (ep::CRASHLOG | ep::SYSLOG | ep::IOREPORT, 1) => {
            System::BufferRequest { pages: ((p >> 44) & 0xff) as u8, iova: p & (IOVA_LIMIT - 1) }
        }
        (ep::SYSLOG, 8) => {
            System::SyslogInit { entries: (p & 0xff) as u8, msg_size: ((p >> 24) & 0xff) as u8 }
        }
        (ep::SYSLOG, 5) => System::SyslogEntry { index: (p & 0xff) as u8 },
        (ep::IOREPORT, 0x8 | 0xc) => System::Echo,
        (_, k) => System::Other(k),
    })
}

/// The answer to a buffer request: the buffer placed at `iova`, which must
/// be page aligned and lie wholly under IOVA_LIMIT, or None.
pub fn buffer_reply(endpoint: u8, pages: u8, iova: u64) -> Option<Message> {
    let end = iova.checked_add(u64::from(pages) * PAGE)?;
    if end > IOVA_LIMIT || !iova.is_multiple_of(PAGE) {
        return None;
    }
    let payload = (1u64 << 52) | (u64::from(pages) << 44) | iova;
    Some(Message { endpoint, payload })
}

/// The answer to the request of the OS log: `bytes` placed at `iova`, page
/// aligned, with both inside their fields, or None.
pub fn oslog_reply(bytes: u32, iova: u64) -> Option<Message> {
    let page = iova / PAGE;
    let fits = u64::from(bytes) < OSLOG_SIZE_LIMIT && page < OSLOG_PAGES_LIMIT;
    if !fits || !iova.is_multiple_of(PAGE) {
        return None;
    }
    let payload = (1u64 << 56) | (u64::from(bytes) << 36) | page;
    Some(Message { endpoint: ep::OSLOG, payload })
}

/// The syslog acknowledgement of entry `index`: the same message back.
pub fn syslog_ack(index: u8) -> Message {
    Message { endpoint: ep::SYSLOG, payload: (5u64 << 52) | u64::from(index) }
}
