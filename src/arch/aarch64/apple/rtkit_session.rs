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

//! One coprocessor, from its wake to running and on: the boot handshake
//! (rtkit_boot.rs) over its ASC mailbox (asc_mailbox.rs), and RTKit
//! endpoints served as Linux `rtkit.c` serves them. A buffer request is
//! answered with memory the caller maps through the IOMMU of the coprocessor;
//! an I/O report of type 0x8 or 0xc is sent back as it came; a syslog
//! entry is acknowledged on the next poll. Messages for the coprocessor
//! own endpoints go to its driver. Pure over `AscRegs` and `Buffers`.

use super::asc_mailbox::{AscRegs, Mailbox, Received};
use super::rtkit::{ep, mgmt, Message};
use super::rtkit_boot::Boot;
pub use super::rtkit_session_types::*;
use super::rtkit_system::{syslog_ack, system};

pub struct Session<R: AscRegs> {
    pub(super) mbox: Mailbox<R>,
    pub(super) boot: Boot,
    pub(super) held: [Option<Message>; HELD_MAX],
    pub(super) held_len: usize,
    /// Endpoints whose buffer was given, one bit each.
    pub(super) given: u32,
    pub(super) ack: Option<u8>,
    pub(super) stopped: bool,
    pub(super) app_started: [u32; 8],
}

impl<R: AscRegs> Session<R> {
    /// Wake the coprocessor: IOP power INIT, held if the FIFO is full.
    pub fn wake(regs: R) -> Self {
        let (boot, first) = Boot::wake();
        let mut s = Self::at(regs, boot);
        let _ = s.send(first);
        s
    }

    /// Wait for the hello of a coprocessor that was started just now, as
    /// macOS 26.7.3 (25G342) does for MTP: the wake is for one that sleeps.
    pub fn listen(regs: R) -> Self {
        Self::at(regs, Boot::listen())
    }

    fn at(regs: R, boot: Boot) -> Self {
        Session {
            mbox: Mailbox::new(regs),
            boot,
            held: [None; HELD_MAX],
            held_len: 0,
            given: 0,
            ack: None,
            stopped: false,
            app_started: [0; 8],
        }
    }

    pub fn running(&self) -> bool {
        !self.stopped && self.boot.running()
    }

    /// Send to the endpoint of the coprocessor, once the session runs.
    pub fn send_app(&mut self, m: Message) -> Result<(), SessionError> {
        if !self.running() || m.endpoint < ep::APP_FIRST {
            return Err(SessionError::Stopped);
        }
        self.send(m)
    }

    /// Queue `m` behind what is held, and post as much as the FIFO takes.
    pub(super) fn send(&mut self, m: Message) -> Result<(), SessionError> {
        let slot = self.held.get_mut(self.held_len).ok_or(SessionError::Stalled)?;
        *slot = Some(m);
        self.held_len += 1;
        self.flush();
        Ok(())
    }

    fn flush(&mut self) {
        let mut sent = 0;
        while let Some(m) = self.held[..self.held_len].get(sent).copied().flatten() {
            if self.mbox.send(m).is_err() {
                break;
            }
            sent += 1;
        }
        self.held.copy_within(sent..self.held_len, 0);
        self.held_len -= sent;
    }

    /// Post what is held, then read and answer one message.
    pub fn poll<B: Buffers>(&mut self, buffers: &mut B) -> Result<Event, SessionError> {
        if self.stopped {
            return Err(SessionError::Stopped);
        }
        let r = self.poll_once(buffers);
        self.stopped = r.is_err();
        r
    }

    fn poll_once<B: Buffers>(&mut self, buffers: &mut B) -> Result<Event, SessionError> {
        if let Some(index) = self.ack.take() {
            self.send(syslog_ack(index))?;
        }
        self.flush();
        let m = match self.mbox.recv() {
            None => return Ok(Event::Idle),
            Some(Received::NotAMessage { .. }) => return Ok(Event::Dropped),
            Some(Received::Message(m)) => m,
        };
        if m.endpoint == ep::MGMT {
            let out = self.boot.step(mgmt(m.payload)).map_err(SessionError::Boot)?;
            for reply in out.iter() {
                self.send(reply)?;
            }
            return Ok(Event::Handled);
        }
        let Some(sys) = system(m) else {
            return if self.boot.running() {
                Ok(Event::App(m))
            } else {
                Err(SessionError::Early(m))
            };
        };
        self.serve(m, sys, buffers)
    }
}
