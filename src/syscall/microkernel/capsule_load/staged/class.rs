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

//! The class a broker load is charged to (ADR 0004, bounds page, and the
//! installer page, rule 4): read from the caps of the attested parent, never
//! of the installer. A launcher holds `SpawnWindow`, a program that may
//! start its own children `ProcessSpawn`; and whether a run fits the share
//! of its class at all. Pure, so `kernel_proofs` holds it.

use super::super::stage_bounds::{account_frames, share, Class, Pages};
use crate::capabilities::Capability;

/// The class of a load for a parent holding `caps`.
pub(crate) fn class_of(caps: u64) -> Class {
    if caps & Capability::SpawnWindow.bit() != 0 {
        Class::Broker
    } else if caps & Capability::ProcessSpawn.bit() != 0 {
        Class::Spawn
    } else {
        Class::Open
    }
}

/// Whether a run of `pages` frames can ever be charged to `class` on this
/// machine: within the share of the class and what one account may hold.
/// Refused at step 3, before an entry or a promise is taken (ENOMEM).
pub(crate) fn fits(class: Class, pages: Pages, usable: usize) -> bool {
    pages.get() <= share(class, usable).min(account_frames(class, usable))
}
