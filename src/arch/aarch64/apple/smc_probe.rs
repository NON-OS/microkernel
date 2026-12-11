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
//! Waking the SMC and asking where its shared buffer lies: the RTKit
//! session is woken with `SramBuffers`, endpoint 0x20 started, and
//! INITIALIZE sent; the answer of the SMC is the address of the buffer. On the M5
//! that address is in none of the SMC windows of the ADT, so a first boot
//! reports it (and the RTKit buffers the SMC named) rather than trust it;
//! once known, `Smc::new` holds every later answer to that SRAM window.
//! Bounded by `POLLS_MAX` polls and the deadline of the caller. Pure.

use super::asc_mailbox::AscRegs;
use super::rtkit::Message;
use super::rtkit_session::{Event, Session, SessionError};
use super::smc::{Smc, ENDPOINT};
use super::smc_sram::SramBuffers;

pub const POLLS_MAX: u32 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeError {
    Session(SessionError),
    Timeout,
}

pub struct Probed<R: AscRegs> {
    pub session: Session<R>,
    pub buffers: SramBuffers,
    /// The answer of INITIALIZE: the address of the shared buffer, as the SMC sees it.
    pub shmem: u64,
}

pub fn probe<R: AscRegs>(regs: R, expired: impl Fn() -> bool) -> Result<Probed<R>, ProbeError> {
    let mut session = Session::wake(regs);
    let mut buffers = SramBuffers::default();
    let mut asked = false;
    for _ in 0..POLLS_MAX {
        if expired() {
            break;
        }
        if session.running() && !asked {
            session.start_app(ENDPOINT).map_err(ProbeError::Session)?;
            session
                .send_app(Message { endpoint: ENDPOINT, payload: Smc::initialize() })
                .map_err(ProbeError::Session)?;
            asked = true;
        }
        match session.poll(&mut buffers).map_err(ProbeError::Session)? {
            Event::App(m) if asked && m.endpoint == ENDPOINT => {
                return Ok(Probed { session, buffers, shmem: m.payload });
            }
            _ => {}
        }
    }
    Err(ProbeError::Timeout)
}
