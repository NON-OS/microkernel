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

//! the endpoints past management of RTKit, served for a session
//! (rtkit_session.rs) as Linux `rtkit.c` serves them. Each endpoint
//! buffer is given once; the crash log asking again means a crash.

use super::asc_mailbox::AscRegs;
use super::rtkit::{ep, Message};
use super::rtkit_session::{Buffers, Event, Named, Session, SessionError};
use super::rtkit_system::{buffer_reply, oslog_reply, System};

const PAGE: u64 = 4096;

impl<R: AscRegs> Session<R> {
    pub(super) fn serve<B: Buffers>(
        &mut self,
        m: Message,
        sys: System,
        buffers: &mut B,
    ) -> Result<Event, SessionError> {
        let e = m.endpoint;
        // `system` routes the endpoints of only RTKit (below 0x20) here; an
        // endpoint with no bit is refused all the same, never shifted out.
        let bit = 1u32.checked_shl(u32::from(e)).ok_or(SessionError::BadBuffer(e))?;
        match sys {
            System::BufferRequest { .. } | System::OslogBufferRequest { .. }
                if self.given & bit != 0 =>
            {
                Err(if e == ep::CRASHLOG {
                    SessionError::Crashed
                } else {
                    SessionError::BadBuffer(e)
                })
            }
            System::BufferRequest { pages, iova } => {
                if own(buffers, e, u64::from(pages) * PAGE, iova)? {
                    self.given |= bit;
                    return Ok(Event::Handled);
                }
                let at = buffers.give(e, u64::from(pages) * PAGE, (iova != 0).then_some(iova));
                let at = at.ok_or(SessionError::NoBuffer(e))?;
                let reply = buffer_reply(e, pages, at).ok_or(SessionError::BadBuffer(e))?;
                self.given |= bit;
                self.send(reply).map(|()| Event::Handled)
            }
            System::OslogBufferRequest { bytes, iova } => {
                if own(buffers, e, u64::from(bytes), iova)? {
                    self.given |= bit;
                    return Ok(Event::Handled);
                }
                let at = buffers.give(e, u64::from(bytes), (iova != 0).then_some(iova));
                let at = at.ok_or(SessionError::NoBuffer(e))?;
                let reply = oslog_reply(bytes, at).ok_or(SessionError::BadBuffer(e))?;
                self.given |= bit;
                self.send(reply).map(|()| Event::Handled)
            }
            System::SyslogEntry { index } => {
                self.ack = Some(index);
                Ok(Event::Syslog { index })
            }
            System::Echo => self.send(m).map(|()| Event::Handled),
            System::SyslogInit { .. } | System::Other(_) => Ok(Event::Handled),
        }
    }
}

/// Whether the buffer `e` asks for is memory the coprocessor has already.
fn own<B: Buffers>(buffers: &mut B, e: u8, bytes: u64, at: u64) -> Result<bool, SessionError> {
    if at == 0 {
        return Ok(false);
    }
    match buffers.named(e, bytes, at) {
        Named::Given => Ok(false),
        Named::Own => Ok(true),
        Named::Refused => Err(SessionError::NoBuffer(e)),
    }
}
