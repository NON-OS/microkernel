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


//! The object capability as the target object model states it
//! (docs/architecture/07-target-object-model.md): a slot in a process flat
//! table, its derivation link, and the calls that move authority between
//! slots. `Formal.Cap` in formal/ is the specification these refine.

/// Slots per table. Handle 0 is never valid, so a table holds 4,095.
pub const SLOTS: usize = 4096;

/// The table of a process, by its index in the state of the core.
pub type Pid = u32;

/// An index into the table of a process; 0 is never valid.
pub type Handle = u32;

/// A slot: a process and an index into its table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotRef {
    pub pid: Pid,
    pub handle: Handle,
}

/// One capability. `born` is the step count of the core when the slot was filled;
/// a parent is always older than its child, which keeps the links a forest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cap {
    pub object: u64,
    pub kind: u8,
    pub rights: u16,
    pub badge: u64,
    pub parent: Option<SlotRef>,
    pub born: u64,
}

/// The table of a process. The table of a dead process is empty and refuses writes.
#[derive(Clone, Copy)]
pub struct Table {
    pub live: bool,
    pub slots: [Option<Cap>; SLOTS],
}

impl Table {
    pub const EMPTY: Table = Table { live: false, slots: [None; SLOTS] };
}

/// What a caller asks of the core. Every handle names a slot in the
/// the table of caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// A derived copy of `src` into the empty `dst`, rights narrowed.
    Copy { src: Handle, dst: Handle, rights: u16 },
    /// As Copy, also setting a badge on a capability that has none.
    Mint { src: Handle, dst: Handle, rights: u16, badge: u64 },
    /// `src` moves to the empty `dst`; its children follow it.
    Move { src: Handle, dst: Handle },
    /// The slot is cleared; its children hang off its parent.
    Delete { slot: Handle },
    /// Everything derived from the slot, in every table, is cleared.
    Revoke { slot: Handle },
}

/// Why a call changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapError {
    NoCaller,
    BadHandle,
    Empty,
    Occupied,
    RightsGrow,
    AlreadyBadged,
    ClockExhausted,
}
