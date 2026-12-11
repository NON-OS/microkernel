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
//! Signal colours: the state of a thing a screen shows as data, the same
//! everywhere (the buildings of the City, the rows of a dashboard, a job status).
//! Healthy is the accent (Paper a shade deeper, as its accent is under
//! body contrast on the raised surface), waiting the warning role, failing the bad role,
//! idle the metadata role; working, which no role names, is a magenta each
//! scheme sets to hold body contrast on its grounds. theme_proofs holds every
//! signal to the floor of its scheme on ground, surface and raised.

use super::roles::{Roles, HIGH_CONTRAST, INK, PAPER};

/// What a thing is doing, by what it needs from the eye.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// Passing, sealed, online.
    Healthy,
    /// An agent or a job at work on it now.
    Working,
    /// Waiting on the owner, or under load.
    Waiting,
    /// Failed or refused.
    Failing,
    /// Nothing has happened to it yet.
    Idle,
}

pub const ALL: [Signal; 5] =
    [Signal::Healthy, Signal::Working, Signal::Waiting, Signal::Failing, Signal::Idle];

/// The signal of a scheme colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signals {
    pub healthy: u32,
    pub working: u32,
    pub waiting: u32,
    pub failing: u32,
    pub idle: u32,
}

impl Signals {
    /// The colour of `s`.
    pub const fn of(&self, s: Signal) -> u32 {
        match s {
            Signal::Healthy => self.healthy,
            Signal::Working => self.working,
            Signal::Waiting => self.waiting,
            Signal::Failing => self.failing,
            Signal::Idle => self.idle,
        }
    }
}

const fn from_roles(r: &Roles, healthy: u32, working: u32) -> Signals {
    Signals { healthy, working, waiting: r.warn, failing: r.bad, idle: r.text3 }
}

pub const INK_SIGNALS: Signals = from_roles(&INK, INK.accent, 0xFFFF_5CE1);
pub const PAPER_SIGNALS: Signals = from_roles(&PAPER, 0xFF00_6A70, 0xFFA3_1478);
pub const HIGH_CONTRAST_SIGNALS: Signals =
    from_roles(&HIGH_CONTRAST, HIGH_CONTRAST.accent, 0xFFFF_99F0);
