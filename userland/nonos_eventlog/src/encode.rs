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
//! An event body as bytes, and the one text field each kind may carry.

use alloc::vec::Vec;

use crate::error::LogError;
use crate::event::Event;

macro_rules! each {
    ($e:expr, $b:ident => $body:expr, seal $s:ident => $seal:expr, unknown $u:ident => $unk:expr) => {
        match $e {
            Event::Seal($s) => $seal,
            Event::Unknown { body: $u, .. } => $unk,
            Event::Fork($b) => $body,
            Event::TaskOpen($b) => $body,
            Event::TaskClose($b) => $body,
            Event::Edit($b) => $body,
            Event::TestRun($b) => $body,
            Event::TestSealed($b) => $body,
            Event::Refusal($b) => $body,
            Event::CapsuleStart($b) => $body,
            Event::CapsuleExit($b) => $body,
            Event::BoxRun($b) => $body,
            Event::ComputeLoad($b) => $body,
            Event::EngineStats($b) => $body,
            Event::EngineWave($b) => $body,
            Event::EngineReplay($b) => $body,
            Event::EngineAgent($b) => $body,
            Event::BuildDone($b) => $body,
            Event::Receipt($b) => $body,
            Event::Wallet($b) => $body,
            Event::Permission($b) => $body,
            Event::SealedApproval($b) => $body,
            Event::Command($b) => $body,
            Event::PeerVisit($b) => $body,
            Event::Message($b) => $body,
        }
    };
}

impl<'a> Event<'a> {
    pub fn encode_body(&self, out: &mut Vec<u8>) -> Result<(), LogError> {
        if self.text().is_some_and(|t| t.len() > crate::MAX_TEXT) {
            return Err(LogError::TextTooLong);
        }
        each!(self, b => b.encode(out), seal s => out.extend_from_slice(s), unknown _u => {
            return Err(LogError::Misplaced)
        });
        Ok(())
    }

    /// The one text field the kind carries, if it has one.
    pub fn text(&self) -> Option<&'a str> {
        Some(match self {
            Event::TaskOpen(b) => b.title,
            Event::Edit(b) => b.path,
            Event::TestRun(b) => b.suite,
            Event::TestSealed(b) => b.suite,
            Event::Refusal(b) => b.capsule,
            Event::CapsuleStart(b) => b.capsule,
            Event::BoxRun(b) => b.preset,
            Event::EngineStats(b) => b.model,
            Event::BuildDone(b) => b.target,
            Event::Wallet(b) => b.memo,
            Event::Permission(b) => b.subject,
            Event::SealedApproval(b) => b.suite,
            Event::Command(b) => b.arg,
            Event::Message(b) => b.text,
            _ => return None,
        })
    }
}
