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
//! Switching between speakers and headphones while the driver serves.
//!
//! The headphone jack is read twice a second, and at once when the codec
//! has sent an unsolicited response since the last read (a jack event, if
//! firmware left a pin's reporting enabled). A change programs every
//! output's pin for the new state (`codec::jack::apply`): speakers off with
//! headphones in, back on when they come out. A switch cut short by a verb
//! unanswered is made again at the next read that answers, whichever way
//! the jack then reads, so no speaker is left off with nothing plugged in. A jack read that fails is
//! tried again later, later each time it fails, and a codec that answers
//! none of a bounded run of them is logged once and not read again
//! (`jack_schedule`). The controller is then reset and the codec
//! programmed again (`codec_reset`), up to RESETS_MAX times with no answer
//! between; after that the codec is not read again, and the outputs stay as
//! they were last set.

use super::jack_schedule::{JackSchedule, JackState};
use crate::clock::now_ms;
use crate::controller::codec::jack;
use crate::setup::{Driver, Line};

/// Controller resets for a lost codec with no answer between them.
pub const RESETS_MAX: u8 = 3;

pub(super) struct JackPoll {
    schedule: JackSchedule,
    resets: u8,
    /// A switch was cut short: the outputs may be set for neither state.
    torn: bool,
}

impl JackPoll {
    pub(super) fn new() -> Self {
        JackPoll { schedule: JackSchedule::new(now_ms()), resets: 0, torn: false }
    }

    /// Read the jack when it is due. True when the codec was just found lost
    /// and the controller is to be reset; the jack is then read again from
    /// the start of its schedule.
    pub(super) fn poll(&mut self, d: &mut Driver) -> bool {
        if !self.schedule.due(now_ms(), d.link.unsolicited()) {
            return false;
        }
        let ok = follow(d, &mut self.torn);
        self.schedule.answered(ok);
        if ok {
            self.resets = 0;
        }
        if self.schedule.state() != JackState::Lost {
            return false;
        }
        if self.resets < RESETS_MAX {
            self.resets += 1;
            self.schedule = JackSchedule::new(now_ms());
            return true;
        }
        Line::new("[HDA] codec stopped answering; headphone jack no longer read").emit();
        false
    }
}

/// Read the jack and switch the outputs if it changed, or if the last switch
/// was cut short (`torn`). False when any verb went unanswered, which is
/// what the schedule backs off from.
fn follow(d: &mut Driver, torn: &mut bool) -> bool {
    let Ok(plugged) = jack::plugged(&mut d.link, &d.codec, &d.plan) else { return false };
    if plugged == d.status.plugged && !*torn {
        return true;
    }
    *torn = jack::apply(&mut d.link, &d.codec, &d.plan, plugged).is_err();
    if *torn {
        return false;
    }
    let changed = plugged != d.status.plugged;
    d.status.plugged = plugged;
    if !changed {
        return true;
    }
    let what = if plugged { "in, speakers off" } else { "out, speakers on" };
    Line::new("[HDA] headphones ").s(what).emit();
    true
}
