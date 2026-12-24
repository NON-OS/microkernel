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
//! From a kind number and body bytes to an `Event`, the body read whole.

use crate::body::*;
use crate::bytes::Cursor;
use crate::error::LogError;
use crate::event::Event;
use crate::kind::{Kind, Source};

pub fn decode(kind: u16, body: &[u8]) -> Result<Event<'_>, LogError> {
    let Some(known) = Kind::from_u16(kind) else {
        // The kinds of the log are those of the format: a new one is a new version.
        if kind >> 8 == Source::Log as u16 {
            return Err(LogError::BadValue);
        }
        return Ok(Event::Unknown { kind, body });
    };
    let mut c = Cursor::new(body);
    let c = &mut c;
    let event = match known {
        Kind::Seal => Event::Seal(c.array()?),
        Kind::Fork => Event::Fork(Fork::decode(c)?),
        Kind::TaskOpen => Event::TaskOpen(TaskOpen::decode(c)?),
        Kind::TaskClose => Event::TaskClose(TaskClose::decode(c)?),
        Kind::Edit => Event::Edit(Edit::decode(c)?),
        Kind::TestRun => Event::TestRun(TestRun::decode(c)?),
        Kind::TestSealed => Event::TestSealed(TestSealed::decode(c)?),
        Kind::Refusal => Event::Refusal(Refusal::decode(c)?),
        Kind::CapsuleStart => Event::CapsuleStart(CapsuleStart::decode(c)?),
        Kind::CapsuleExit => Event::CapsuleExit(CapsuleExit::decode(c)?),
        Kind::BoxRun => Event::BoxRun(BoxRun::decode_v1(c)?),
        Kind::BoxRunV2 => Event::BoxRun(BoxRun::decode(c)?),
        Kind::ComputeLoad => Event::ComputeLoad(ComputeLoad::decode(c)?),
        Kind::EngineStats => Event::EngineStats(EngineStats::decode(c)?),
        Kind::EngineWave => Event::EngineWave(EngineWave::decode(c)?),
        Kind::EngineReplay => Event::EngineReplay(EngineReplay::decode(c)?),
        Kind::EngineAgent => Event::EngineAgent(EngineAgent::decode(c)?),
        Kind::BuildDone => Event::BuildDone(BuildDone::decode(c)?),
        Kind::Receipt => Event::Receipt(Receipt::decode(c)?),
        Kind::Wallet => Event::Wallet(Wallet::decode(c)?),
        Kind::Permission => Event::Permission(Permission::decode(c)?),
        Kind::SealedApproval => Event::SealedApproval(SealedApproval::decode(c)?),
        Kind::Command => Event::Command(Command::decode(c)?),
        Kind::PeerVisit => Event::PeerVisit(PeerVisit::decode(c)?),
        Kind::Message => Event::Message(Message::decode(c)?),
    };
    c.finish()?;
    Ok(event)
}
