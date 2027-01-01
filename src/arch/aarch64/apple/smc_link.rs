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

//! The one session with the SMC the kernel holds: its RTKit woken, endpoint
//! 0x20 started, INITIALIZE asked, then the keys read in rounds
//! (smc_rounds.rs). Each `step` takes at most `MESSAGES_MAX` messages, sends
//! at most what one turn asks, and returns: nothing here waits. An SMC that
//! is not up `BRING_UP_NS` after the wake has failed. Any error is final: the
//! caller drops the link. No key is written. With the region of the shared
//! buffer (`within`) the SMC is also asked what some keys are
//! (smc_infos.rs); the caller reads those words. Pure.

use super::asc_mailbox::AscRegs;
use super::rtkit::Message;
use super::rtkit_session::{Event, Session, SessionError};
use super::smc::{Inbound, Smc, SmcError, ENDPOINT, MSG_NOTIFICATION};
use super::smc_events::battery_changed;
use super::smc_infos::{Asked, Infos};
use super::smc_keys::Key;
use super::smc_own_memory::OwnMemory;
use super::smc_rounds::{Rounds, Turn};
use super::smc_value::Value;

pub const BRING_UP_NS: u64 = 2_000_000_000;
/// Messages one step takes, so an SMC that never stops talking holds nobody.
pub const MESSAGES_MAX: usize = 16;
/// Messages the bring-up takes in all, for one that talks past its deadline.
const BRING_UP_MESSAGES: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkError {
    Session(SessionError),
    Smc(SmcError),
    /// Not up in time.
    Timeout,
}

/// What a step came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Nothing,
    /// The SMC answered INITIALIZE: its keys are read from here on.
    Up,
    LidButton,
    Battery,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Waking,
    Asked,
    Up,
}

pub struct Link<R: AscRegs> {
    session: Session<R>,
    pub(super) memory: OwnMemory,
    pub(super) smc: Smc,
    pub(super) rounds: Rounds,
    state: State,
    deadline: u64,
    taken: u32,
    /// The answer of INITIALIZE.
    pub(super) buffer: u64,
    /// That buffer was held to its region.
    pub(super) placed: bool,
    /// Ask what some keys are, once they were all read.
    pub(super) ask: bool,
    pub(super) infos: Option<Infos>,
    pub(super) asked: Option<Asked>,
}

impl<R: AscRegs> Link<R> {
    /// Wake the SMC behind `regs`, which `memory` gives nothing of the machine.
    pub fn wake(regs: R, memory: OwnMemory, now: u64) -> Self {
        Link {
            session: Session::wake(regs),
            memory,
            smc: Smc::without_buffer(),
            rounds: Rounds::new(),
            state: State::Waking,
            deadline: now.saturating_add(BRING_UP_NS),
            taken: 0,
            buffer: 0,
            placed: false,
            ask: false,
            infos: None,
            asked: None,
        }
    }

    pub fn got(&self, key: Key) -> Option<Value> {
        self.rounds.got(key)
    }

    /// Where the SMC says its shared buffer lies; 0 until it is up.
    pub fn buffer(&self) -> u64 {
        self.buffer
    }

    pub fn step(&mut self, now: u64) -> Result<Told, LinkError> {
        let was = self.state;
        let heard = self.take()?;
        if self.state == State::Up {
            return if was == State::Up { self.read(now) } else { Ok(Told::Up) };
        }
        self.taken = self.taken.saturating_add(heard);
        // Something heard is progress: a step that came late is not the
        // fault of the SMC.
        if now >= self.deadline && (heard == 0 || self.taken >= BRING_UP_MESSAGES) {
            return Err(LinkError::Timeout);
        }
        if self.state == State::Waking && self.session.running() {
            self.session.start_app(ENDPOINT).map_err(LinkError::Session)?;
            self.send(Smc::initialize())?;
            self.state = State::Asked;
        }
        Ok(Told::Nothing)
    }

    fn send(&mut self, payload: u64) -> Result<(), LinkError> {
        let m = Message { endpoint: ENDPOINT, payload };
        self.session.send_app(m).map_err(LinkError::Session)
    }

    /// Take what the SMC sent, and count it.
    fn take(&mut self) -> Result<u32, LinkError> {
        let mut heard = 0;
        for _ in 0..MESSAGES_MAX {
            match self.session.poll(&mut self.memory).map_err(LinkError::Session)? {
                Event::Idle => break,
                Event::App(m) if m.endpoint == ENDPOINT => self.answer(m.payload)?,
                _ => {}
            }
            heard += 1;
        }
        Ok(heard)
    }

    fn answer(&mut self, msg: u64) -> Result<(), LinkError> {
        // Until INITIALIZE is answered any message would count as its answer.
        if self.state == State::Waking
            || self.state == State::Asked && msg as u8 == MSG_NOTIFICATION
        {
            return Ok(());
        }
        if self.state == State::Asked {
            let placed = self.smc.inbound(msg).map_err(LinkError::Smc)?;
            self.placed = matches!(placed, Inbound::Ready { .. });
            (self.buffer, self.state) = (msg, State::Up);
            return Ok(());
        }
        let told = match &mut self.infos {
            Some(infos) => infos.inbound(&mut self.smc, msg),
            None => self.rounds.poll.inbound(&mut self.smc, msg),
        }
        .map_err(LinkError::Smc)?;
        if told.is_some_and(battery_changed) {
            self.rounds.battery_due();
        }
        Ok(())
    }

    fn read(&mut self, now: u64) -> Result<Told, LinkError> {
        if self.infos.is_some() {
            if let Some(send) = self.info(now)? {
                return send.map_or(Ok(()), |msg| self.send(msg)).map(|()| Told::Nothing);
            }
        }
        match self.rounds.turn(&mut self.smc, now).map_err(LinkError::Smc)? {
            Turn::Send(msg) => self.send(msg).map(|()| Told::Nothing),
            Turn::LidButton => Ok(Told::LidButton),
            Turn::Battery => {
                self.start_infos();
                Ok(Told::Battery)
            }
            Turn::Idle => Ok(Told::Nothing),
        }
    }
}
