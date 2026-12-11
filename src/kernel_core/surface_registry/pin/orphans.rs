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

//! `Orphan` and `ORPHANS`: frames of surfaces unmapped by the registering
//! process while another still had them attached; `reclaim` frees those no
//! one maps under the gate, then their DMA runs outside it.

use alloc::vec::Vec;
use spin::Mutex;

use crate::memory::addr::PhysAddr;
use crate::smp::lock_responsive;

use super::super::types::SurfaceHandle;
use super::gate::GATE;
use super::orphans_free::free_orphans;
use super::reclaim_rule::reclaim_in;

pub(super) struct Orphan {
    pub owner: u32,
    pub handle: SurfaceHandle,
    /* The frame list of the surface, by page index, for matching mappings. */
    pub frames: Vec<PhysAddr>,
    /* The frames the project really unmapped, freed by `reclaim`. */
    pub free: Vec<PhysAddr>,
    /* The DMA run the frames belong to, freed through the broker. */
    pub grant: Option<(u64, u64)>,
    /* The tables of the exited group, which map the frames until they are freed. */
    pub tables: u64,
}

/*
 * Frames of surfaces the project unmapped while another process still had
 * them attached, owned by the registry until no attach record is left.
 */
pub(super) static ORPHANS: Mutex<Vec<Orphan>> = Mutex::new(Vec::new());

/* Free every orphaned frame list that no other process maps any more, under
 * GATE; then the DMA runs held for them, once GATE is let go:
 * the free_unheld of grant_run takes it itself. Taken inside, every reclaim (a
 * drop_attach, an munmap, a process exit) froze the surface path on every
 * CPU (reclaim_rule.rs). */
pub fn reclaim() {
    reclaim_in(|| lock_responsive(&GATE), |_| free_orphans(), super::grant_run::free_unheld);
}
