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

//! The live-boot rule and its latch, pure so the host proofs mount this file
//! as it is (`live.rs` feeds it the plan read).

use core::sync::atomic::{AtomicU8, Ordering};

/// What a read of the chosen disk's plan found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlanRead {
    /// A plan; `true` when its volume is empty (`Plan::is_live`).
    Plan { empty_volume: bool },
    /// The sector does not hold a plan.
    NoPlan,
    /// No driver of the kernel's brought the disk up, and the loader read
    /// the store: a live stick the kernel cannot drive.
    DeadWithStoreCopy,
    /// Any other failure, a disk not ready among them.
    Unknown,
}

/// Whether the boot is live, `None` when the read decides nothing.
pub(super) fn live_rule(read: PlanRead) -> Option<bool> {
    match read {
        PlanRead::Plan { empty_volume } => Some(empty_volume),
        PlanRead::NoPlan | PlanRead::DeadWithStoreCopy => Some(true),
        PlanRead::Unknown => None,
    }
}

const UNDECIDED: u8 = 0;
const LIVE: u8 = 1;
const INSTALLED: u8 = 2;

/// The first definite answer of the boot. Later answers change nothing.
pub(super) struct Latch(AtomicU8);

impl Latch {
    pub(super) const fn new() -> Self {
        Latch(AtomicU8::new(UNDECIDED))
    }

    pub(super) fn decide(&self, answer: Option<bool>) {
        if let Some(live) = answer {
            let state = if live { LIVE } else { INSTALLED };
            let _ = self.0.compare_exchange(UNDECIDED, state, Ordering::AcqRel, Ordering::Acquire);
        }
    }

    /// The answer, `None` while undecided.
    pub(super) fn get(&self) -> Option<bool> {
        match self.0.load(Ordering::Acquire) {
            LIVE => Some(true),
            INSTALLED => Some(false),
            _ => None,
        }
    }
}
