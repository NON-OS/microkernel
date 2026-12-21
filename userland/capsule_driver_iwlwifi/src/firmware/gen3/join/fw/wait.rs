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

//! The bounded waits on the firmware: for a received frame or a session
//! event, for every queued management frame to be answered, and for a
//! session event to take. What the firmware posts meanwhile still goes
//! through the inbox.

use super::super::super::dev::{Flow, WaitError};
use super::super::super::region::{Clock, Region};
use super::super::super::station::session::Session;
use super::Fw;
use crate::regs::Mmio;

impl<M: Mmio, R: Region + ?Sized, C: Clock> Fw<'_, '_, M, R, C> {
    /// Wait up to `ms` for a received frame or a session event. `Ok(false)`
    /// when none came; an error when the firmware raised its error cause.
    pub fn wait(&mut self, ms: u32) -> Result<bool, WaitError> {
        if !self.inbox.frames.is_empty() || self.inbox.session.is_some() {
            return Ok(true);
        }
        let (q, inbox) = (&mut *self.q, &mut *self.inbox);
        match self.dev.wait(self.clock, ms, &mut |p| {
            if inbox.route(p, q) {
                Flow::Done
            } else {
                Flow::Continue
            }
        }) {
            Ok(()) => Ok(true),
            Err(WaitError::TimedOut) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Wait up to `ms` for the firmware to answer every queued management
    /// frame (a leaving station's deauthentication before its queues go).
    pub fn settle(&mut self, ms: u32) {
        if self.q.mgmt.in_flight() == 0 {
            return;
        }
        let (q, inbox) = (&mut *self.q, &mut *self.inbox);
        let _ = self.dev.wait(self.clock, ms, &mut |p| {
            inbox.route(p, q);
            if q.mgmt.in_flight() == 0 {
                Flow::Done
            } else {
                Flow::Continue
            }
        });
    }

    /// Wait up to `ms` for a session event and take it.
    pub fn wait_session(&mut self, ms: u32) -> Result<Option<Session>, WaitError> {
        if self.inbox.session.is_none() {
            let (q, inbox) = (&mut *self.q, &mut *self.inbox);
            let got = self.dev.wait(self.clock, ms, &mut |p| {
                inbox.route(p, q);
                if inbox.session.is_some() {
                    Flow::Done
                } else {
                    Flow::Continue
                }
            });
            match got {
                Ok(()) | Err(WaitError::TimedOut) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(self.inbox.session.take())
    }
}
