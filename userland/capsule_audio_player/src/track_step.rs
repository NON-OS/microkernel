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
//! The ink of the duration beside a command block.
//! A track load advanced a tick at a time, and what it hands the player when
//! it is in (track).

use nonos_libc::mk_time_millis;

use crate::decode::Decoder;
use crate::loading::Step;
use crate::model::TrackMeta;
use crate::track_fmt::format_of;
use crate::transport::Transport;
use crate::waveform::Waveform;

use super::{Box, Loaded, Loading, STEP_MS};

impl Loading {
    /// One tick's worth of the load. Once decoded through, the decoder goes
    /// to the transport and the waveform comes back.
    pub fn step(&mut self, transport: &mut Transport, meta: &mut TrackMeta) -> Loaded {
        let until = mk_time_millis().saturating_add(STEP_MS);
        match self.load.step(&mut || mk_time_millis() < until) {
            Step::More => Loaded::More,
            Step::Ready(dec, bars) => match finish(transport, meta, dec) {
                Ok(()) => Loaded::Ready(Waveform { buckets: bars }),
                Err(why) => Loaded::Failed(why),
            },
            Step::Failed(why) => Loaded::Failed(why),
        }
    }

    /// What the bar says while the track loads.
    pub fn progress(&self) -> Option<u32> {
        self.load.percent_read()
    }
}

fn finish(
    transport: &mut Transport,
    meta: &mut TrackMeta,
    dec: Box<dyn Decoder>,
) -> Result<(), &'static str> {
    meta.format = format_of(&*dec);
    transport.open(dec)
}
