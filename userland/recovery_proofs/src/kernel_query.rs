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

//! The handoff as the kernel reads it, for one test thread: none, or a
//! flag word. Per thread, so tests that run at once each see their own.

use std::cell::Cell;

use super::super::types::setup::{Choices, DEFAULTS, NETWORK, NETWORK_ON};

thread_local! {
    static WORD: Cell<Option<u64>> = const { Cell::new(None) };
}

/// The one handoff field `profile.rs` reads.
pub struct Handoff;

impl Handoff {
    pub fn has_flag(&self, flag: u64) -> bool {
        WORD.with(|w| w.get().unwrap_or(0) & flag != 0)
    }
}

static HANDOFF: Handoff = Handoff;

pub fn get_handoff() -> Option<&'static Handoff> {
    WORD.with(|w| w.get()).map(|_| &HANDOFF)
}

/// What the loader left this thread: `None` is a kernel with no handoff.
pub fn leave(word: Option<u64>) {
    WORD.with(|w| w.set(word));
}

thread_local! {
    static CHOICES: Cell<Option<Choices>> = const { Cell::new(None) };
}

/// The kernel setup choices of this thread; before any are left, every
/// choice open and the network on.
pub fn setup() -> Choices {
    CHOICES.with(|c| c.get()).unwrap_or_else(|| {
        let mut all = DEFAULTS;
        all.set(NETWORK, NETWORK_ON);
        all
    })
}

pub fn choose(c: Option<Choices>) {
    CHOICES.with(|s| s.set(c));
}

/// As `api/setup.rs` of the kernel has it (setup_glue.rs holds the line).
pub fn network_allowed() -> bool {
    super::profile::boot_profile().network() && setup().network()
}
