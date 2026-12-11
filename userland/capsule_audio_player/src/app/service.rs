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

//! What the window asks of the audio service: the system volume, set and
//! polled, and the stream given back once play has ended.

use nonos_audio_proto::MasterVolume;

use super::{PlayerApp, DRAIN_MS, MASTER_EVERY_MS};
use crate::transport::State;

impl PlayerApp {
    /// Set the system volume, and show what the service says is in force.
    pub(super) fn set_master(&mut self, want: MasterVolume) {
        if let Some(now) = crate::audio_client::set_master(want) {
            self.master = Some(now);
        }
        self.master_due_ms = nonos_libc::mk_uptime_ms() + MASTER_EVERY_MS;
    }

    /// Ask for the system volume every few seconds, for a change made with
    /// the volume keys. True when it changed.
    pub(super) fn poll_master(&mut self) -> bool {
        let now = nonos_libc::mk_uptime_ms();
        if now < self.master_due_ms {
            return false;
        }
        self.master_due_ms = now + MASTER_EVERY_MS;
        let heard = crate::audio_client::master();
        if heard.is_none() || heard == self.master {
            return false;
        }
        self.master = heard;
        true
    }

    /// Play has stopped for good: give the stream back once what the server
    /// holds has played out, so a window left open at the end of its queue
    /// does not keep one of the slots of the service. Play opens a fresh one.
    pub(super) fn ended(&mut self) {
        self.release_ms = Some(nonos_libc::mk_time_millis().saturating_add(DRAIN_MS));
    }

    pub(super) fn release_if_due(&mut self) {
        let Some(at) = self.release_ms else { return };
        if self.transport.state() == State::Playing || self.loading.is_some() {
            self.release_ms = None;
            return;
        }
        if nonos_libc::mk_time_millis() >= at {
            self.release_ms = None;
            self.transport.release();
        }
    }
}
