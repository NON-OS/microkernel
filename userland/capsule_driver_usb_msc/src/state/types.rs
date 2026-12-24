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

//! The state of the driver: the bindings a probe found, the command under
//! way, and the counters.

use super::said::Said;
use super::sense::SENSE_KEPT;
use crate::descriptors::MscBinding;
use crate::protocol::MAX_BINDINGS;

pub struct State {
    pub(super) bindings: [MscBinding; MAX_BINDINGS],
    pub(super) binding_count: usize,
    pub(super) next_tag: u32,
    pub(super) last_tag: u32,
    pub(super) last_data_len: u32,
    pub(super) pending: bool,
    pub(super) probes: u64,
    pub(super) csw_ok: u64,
    pub(super) csw_failed: u64,
    pub(super) phase_errors: u64,
    pub(super) residue_bytes: u64,
    /// The bound device puts residues in its CSWs that do not count what it
    /// moved (`State::residue`); only the bytes that crossed the bus count.
    pub(super) ignore_residue: bool,
    /// The sense a UAS device sent with its last CHECK CONDITION, for the
    /// REQUEST SENSE that asks for it next (sense.rs).
    pub(super) sense: Option<([u8; SENSE_KEPT], usize)>,
    /// What a sense said of the medium (`State::take_said`); whether the
    /// kernel has read or written a sector this boot (`State::held`); and
    /// the failed requests in a row the device was kept after since.
    pub(super) said: Said,
    pub(super) held: bool,
    pub(super) failed: u8,
    /// A WRITE done since the last flush done (unflushed.rs).
    pub(super) unflushed: bool,
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> Self {
        Self {
            bindings: [MscBinding::default(); MAX_BINDINGS],
            binding_count: 0,
            next_tag: 1,
            last_tag: 0,
            last_data_len: 0,
            pending: false,
            probes: 0,
            csw_ok: 0,
            csw_failed: 0,
            phase_errors: 0,
            residue_bytes: 0,
            ignore_residue: false,
            sense: None,
            said: Said::Nothing,
            held: false,
            failed: 0,
            unflushed: false,
        }
    }
}
