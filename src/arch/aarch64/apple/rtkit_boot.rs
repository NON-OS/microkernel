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

//! The boot handshake of RTKit, as the application processor drives it, as a
//! state machine over the management messages (rtkit.rs). The order is
//! Linux (drivers/soc/apple/rtkit.c, `apple_rtkit_wake` and
//! `apple_rtkit_boot`): IOP power INIT is sent; HELLO is answered with the
//! highest version both sides speak; each page of the endpoint map is
//! answered; after the last page the system endpoints the coprocessor
//! announced are started; once its IOP power reads ON, AP power ON is sent;
//! and the coprocessor runs once both read ON. Pure: the mailbox driver
//! moves the messages, and every sequence is fuzzed (userland/apple_proofs).

use super::rtkit::{ap_power, ep, epmap_reply, hello_ack, iop_power, negotiate, power};
use super::rtkit::{start_endpoint, Message, Mgmt};
use super::rtkit_endpoints::Endpoints;
pub use super::rtkit_out::Out;

/// The system endpoints started after the endpoint map, when announced.
pub const STARTED: [u8; 5] = [ep::CRASHLOG, ep::SYSLOG, ep::DEBUG, ep::IOREPORT, ep::OSLOG];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Hello,
    EpMap,
    Power,
    ApPower,
    Running,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// HELLO offered no version this side speaks.
    Version { min: u16, max: u16 },
    /// A management message this phase does not take.
    Unexpected(Phase, Mgmt),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boot {
    phase: Phase,
    pub version: u16,
    pub endpoints: Endpoints,
    pub iop: u16,
    pub ap: u16,
}

const fn on(state: u16) -> bool {
    state & 0xff == power::ON
}

impl Boot {
    /// The handshake start, and the message that wakes the coprocessor.
    pub fn wake() -> (Self, Message) {
        (Self::listen(), iop_power(power::INIT))
    }

    /// The handshake of a coprocessor that says hello unasked.
    pub fn listen() -> Self {
        Boot { phase: Phase::Hello, version: 0, endpoints: Endpoints::default(), iop: 0, ap: 0 }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// One management message from the coprocessor, and what to send back.
    pub fn step(&mut self, m: Mgmt) -> Result<Out, Fault> {
        let mut out = Out::default();
        match (self.phase, m) {
            (Phase::Hello, Mgmt::Hello { min, max }) => {
                let v = negotiate(min, max).ok_or(Fault::Version { min, max })?;
                self.version = v;
                out.push(hello_ack(v));
                self.phase = Phase::EpMap;
            }
            (Phase::EpMap, Mgmt::EpMap { base, bitmap, last }) => {
                self.endpoints.add(base, bitmap);
                out.push(epmap_reply(base, last));
                if last {
                    for e in STARTED.into_iter().filter(|&e| self.endpoints.has(e)) {
                        out.push(start_endpoint(e));
                    }
                    self.phase = Phase::Power;
                }
            }
            // Power reports are recorded whenever they come, as Linux does.
            (_, Mgmt::IopPower(state)) => self.iop = state,
            (phase, Mgmt::ApPower(state)) => {
                self.ap = state;
                // The answer is the state asked for, whole.
                if phase == Phase::ApPower && state == power::ON {
                    self.phase = Phase::Running;
                }
            }
            (phase, m) => return Err(Fault::Unexpected(phase, m)),
        }
        if self.phase == Phase::Power && on(self.iop) {
            out.push(ap_power(power::ON));
            self.phase = Phase::ApPower;
        }
        Ok(out)
    }

    /// Running: both power states read ON.
    pub fn running(&self) -> bool {
        self.phase == Phase::Running && on(self.iop) && on(self.ap)
    }
}
