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

//! What the menu shows: the selection, the countdown, and what to repaint.

use crate::loader::file::BootDevice;
use crate::security::SecurityContext;

/// What changed since the last frame. The display writes only the pixels that
/// differ; the lines are not written again for a tick of the countdown.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dirty {
    Menu,
    Timer,
}

/// What kernel setup makes of the entries.
#[derive(Clone, Copy, Default)]
pub struct Held {
    /// No DMA protection as it holds for this start.
    pub dma_consent: bool,
    /// The Standard entry is checked as Hardened: the saved policy says so.
    pub raised: bool,
    /// The TPM keeps no rollback floor, and this boot cannot begin one.
    pub no_floor: bool,
    /// Nothing is kept on a disk.
    pub keeps_nothing: bool,
}

pub(super) struct Frame<'a> {
    pub sel: usize,
    pub default: usize,
    pub remaining_s: u32,
    pub total_s: u32,
    pub sec: &'a SecurityContext,
    /// The kind of disk this loader was read from, read once before the menu.
    pub boot: BootDevice,
    pub setup: Held,
    /// The last change to No DMA protection is not kept for the next start.
    pub unkept: bool,
    /// The detail of the selected entry is open on the serial mirror.
    pub detail: bool,
}

impl<'a> Frame<'a> {
    pub fn new(
        default: usize,
        total_s: u32,
        sec: &'a SecurityContext,
        boot: BootDevice,
        setup: Held,
    ) -> Self {
        Frame {
            sel: default,
            default,
            remaining_s: total_s,
            total_s,
            sec,
            boot,
            setup,
            unkept: false,
            detail: false,
        }
    }
}
