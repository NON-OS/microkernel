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

//! How far the way from the start of MTP to the keyboard came, and why it
//! ended, as a closed set with a sentence and a code for each: on a Mac there
//! is no serial port to read, so what stops the keyboard must be a thing the
//! screen can say. Nothing here is of a report, a key or when one came.

use super::dchid_start::{Iface, Phase as Of};
use super::mtp_bring_up::BringUpError;
pub use super::mtp_off::Off;
use super::rtkit_boot::{Fault, Phase};
use super::rtkit_session::SessionError;

/// The last step seen done; a start that fails within a step may have gone
/// further.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reached {
    #[default]
    Nothing,
    Started,
    Hello,
    Endpoints,
    Running,
    /// Only packets out of form came.
    Garbled,
    /// Whole packets came and named no interface.
    Nameless,
    /// It named others and not the keyboard.
    Others,
    /// The transport named the keyboard, not all of it yet.
    Named,
    Enabling,
    NotEnabled,
    /// It did not answer the enable of the keyboard.
    Unanswered,
    /// Its FIFO did not take a command whole.
    Untaken,
    /// It said the keyboard is ready with an error.
    Unready,
    Enabled,
}

impl From<Phase> for Reached {
    fn from(p: Phase) -> Self {
        match p {
            Phase::Hello => Reached::Started,
            Phase::EpMap => Reached::Hello,
            Phase::Power | Phase::ApPower => Reached::Endpoints,
            Phase::Running => Reached::Running,
        }
    }
}

impl Reached {
    /// With RTKit running, from what the transport named so far.
    pub fn of(ifaces: &[Option<Iface>]) -> Self {
        let keyboard = ifaces.iter().flatten().find(|i| i.name() == b"keyboard");
        match keyboard.map(|i| i.phase) {
            None => Reached::Running,
            Some(Of::Announcing) => Reached::Named,
            Some(Of::Enabling) => Reached::Enabling,
            Some(Of::Enabled | Of::Ready) => Reached::Enabled,
            Some(Of::Failed) => Reached::NotEnabled,
        }
    }
}

impl From<SessionError> for Off {
    fn from(e: SessionError) -> Self {
        match e {
            SessionError::Crashed => Off::Crashed,
            SessionError::NoBuffer(_) | SessionError::BadBuffer(_) => Off::Buffer,
            SessionError::Boot(Fault::Version { .. }) => Off::Version,
            SessionError::Early(_) => Off::Early,
            _ => Off::Refused,
        }
    }
}

impl From<BringUpError> for Off {
    fn from(e: BringUpError) -> Self {
        match e {
            BringUpError::Timeout => Off::Timeout,
            BringUpError::Session(e) => e.into(),
        }
    }
}
