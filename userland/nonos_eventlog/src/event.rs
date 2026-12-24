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
//! The meaning of one record: its kind and typed body, encoded and decoded.

use crate::body::*;
use crate::error::LogError;
use crate::kind::Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event<'a> {
    Seal([u8; 32]),
    Fork(Fork),
    TaskOpen(TaskOpen<'a>),
    TaskClose(TaskClose),
    Edit(Edit<'a>),
    TestRun(TestRun<'a>),
    TestSealed(TestSealed<'a>),
    Refusal(Refusal<'a>),
    CapsuleStart(CapsuleStart<'a>),
    CapsuleExit(CapsuleExit),
    BoxRun(BoxRun<'a>),
    ComputeLoad(ComputeLoad),
    EngineStats(EngineStats<'a>),
    EngineWave(EngineWave),
    EngineReplay(EngineReplay),
    EngineAgent(EngineAgent),
    BuildDone(BuildDone<'a>),
    Receipt(Receipt),
    Wallet(Wallet<'a>),
    Permission(Permission<'a>),
    SealedApproval(SealedApproval<'a>),
    Command(Command<'a>),
    PeerVisit(PeerVisit),
    Message(Message<'a>),
    /// A kind this reader does not know, kept whole.
    Unknown {
        kind: u16,
        body: &'a [u8],
    },
}

impl<'a> Event<'a> {
    /// The kind number as written; an unknown event keeps the one it came with.
    pub fn kind_number(&self) -> u16 {
        let known = match self {
            Event::Unknown { kind, .. } => return *kind,
            Event::Seal(_) => Kind::Seal,
            Event::Fork(_) => Kind::Fork,
            Event::TaskOpen(_) => Kind::TaskOpen,
            Event::TaskClose(_) => Kind::TaskClose,
            Event::Edit(_) => Kind::Edit,
            Event::TestRun(_) => Kind::TestRun,
            Event::TestSealed(_) => Kind::TestSealed,
            Event::Refusal(_) => Kind::Refusal,
            Event::CapsuleStart(_) => Kind::CapsuleStart,
            Event::CapsuleExit(_) => Kind::CapsuleExit,
            Event::BoxRun(_) => Kind::BoxRunV2,
            Event::ComputeLoad(_) => Kind::ComputeLoad,
            Event::EngineStats(_) => Kind::EngineStats,
            Event::EngineWave(_) => Kind::EngineWave,
            Event::EngineReplay(_) => Kind::EngineReplay,
            Event::EngineAgent(_) => Kind::EngineAgent,
            Event::BuildDone(_) => Kind::BuildDone,
            Event::Receipt(_) => Kind::Receipt,
            Event::Wallet(_) => Kind::Wallet,
            Event::Permission(_) => Kind::Permission,
            Event::SealedApproval(_) => Kind::SealedApproval,
            Event::Command(_) => Kind::Command,
            Event::PeerVisit(_) => Kind::PeerVisit,
            Event::Message(_) => Kind::Message,
        };
        known as u16
    }

    /// The registry kind, or None for a kind this reader does not know.
    pub fn kind(&self) -> Option<Kind> {
        Kind::from_u16(self.kind_number())
    }

    pub fn decode(kind: u16, body: &'a [u8]) -> Result<Event<'a>, LogError> {
        crate::decode::decode(kind, body)
    }
}
