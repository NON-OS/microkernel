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
//! crash log, syslog and I/O report endpoints ask the application
//! processor for, the syslog set-up and entries, and the endpoint map the
//! handshake builds. Pure, as rtkit.rs.

use super::rtkit::{ep, Message};

/// The buffer unit a request counts in.
pub const PAGE: u64 = 4096;
/// The widest device address a buffer reply carries (bits 41:0).
pub const IOVA_LIMIT: u64 = 1 << 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// The endpoint wants `pages` of 4 KiB at a device address; zero means
    /// the application processor chooses it.
    BufferRequest {
        pages: u8,
        iova: u64,
    },
    SyslogInit {
        count: u16,
        entry_size: u16,
    },
    /// Entry `index` of the syslog buffer is ready.
    SyslogEntry {
        index: u8,
    },
    Other(u8),
}

/// A message from one of the endpoints past management of RTKit, or None for
/// management or the endpoint of an application.
pub fn system(m: Message) -> Option<System> {
    if m.endpoint == ep::MGMT || m.endpoint >= ep::APP_FIRST {
        return None;
    }
    let p = m.payload;
    let kind = ((p >> 52) & 0xff) as u8;
    Some(match (m.endpoint, kind) {
        (ep::CRASHLOG | ep::SYSLOG | ep::IOREPORT, 1) => {
            System::BufferRequest { pages: ((p >> 44) & 0xff) as u8, iova: p & (IOVA_LIMIT - 1) }
        }
        (ep::SYSLOG, 8) => System::SyslogInit {
            count: (p & 0xffff) as u16,
            entry_size: ((p >> 24) & 0xffff) as u16,
        },
        (ep::SYSLOG, 5) => System::SyslogEntry { index: (p & 0xff) as u8 },
        (_, k) => System::Other(k),
    })
}

/// The answer to a buffer request: the buffer placed at `iova`, which must
/// lie wholly under IOVA_LIMIT, or None.
pub fn buffer_reply(endpoint: u8, pages: u8, iova: u64) -> Option<Message> {
    let end = iova.checked_add(u64::from(pages) * PAGE)?;
    if end > IOVA_LIMIT || !iova.is_multiple_of(PAGE) {
        return None;
    }
    let payload = (1u64 << 52) | (u64::from(pages) << 44) | iova;
    Some(Message { endpoint, payload })
}

/// The syslog acknowledgement of entry `index`: the same message back.
pub fn syslog_ack(index: u8) -> Message {
    Message { endpoint: ep::SYSLOG, payload: (5u64 << 52) | u64::from(index) }
}

/// The endpoints the coprocessor announced, 256 at most (base 0..=7 of 32).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Endpoints([u32; 8]);

impl Endpoints {
    pub fn add(&mut self, base: u8, bitmap: u32) {
        if let Some(word) = self.0.get_mut(usize::from(base)) {
            *word |= bitmap;
        }
    }

    pub fn has(&self, endpoint: u8) -> bool {
        self.0[usize::from(endpoint / 32)] & (1 << (endpoint % 32)) != 0
    }

    /// Every announced endpoint, in order.
    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ {
        (0..=255u8).filter(|&e| self.has(e))
    }
}
