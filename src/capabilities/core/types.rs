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

use alloc::vec;
use alloc::vec::Vec;

/// Slots per table. Handle 0 is never valid, so a table holds 4,095.
pub const SLOTS: usize = 4096;

/// Object kinds are numbered in the order of `Formal.Cap.Kind`: process 0,
/// address space 1, thread 2, endpoint 3, notification 4, memory object 5,
/// IRQ handler 6, IOMMU domain 7, device 8, port range 9, quota 10,
/// verdict 11. Mint takes only the two below.
pub const KIND_ENDPOINT: u8 = 3;
pub const KIND_NOTIFICATION: u8 = 4;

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

/// One capability. `class` is the capability class its object was created
/// under (`abi/caps.toml`), which the mask of a table must admit; a derived copy
/// keeps it. `born` is the step count of the core when the slot was filled; a
/// parent is always older than its child, which keeps the links a forest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cap {
    pub object: u64,
    pub kind: u8,
    pub class: u8,
    pub rights: u16,
    pub badge: u64,
    pub parent: Option<SlotRef>,
    pub born: u64,
}

/// The table of a process. The table of a dead process is empty and refuses writes.
/// `mask` is the class mask of the process, fixed at creation: bit `c` set admits
/// capabilities of class `c` into the table. `slots` is as long as the
/// process asked for at creation, never longer than `SLOTS`, and never
/// changes length: a handle at or past its end names no slot. A table costs
/// 40 bytes a slot, so a process holding tens of capabilities pays for tens,
/// and every walk over the tables (revoke, reparent) visits only real slots.
#[derive(Clone)]
pub struct Table {
    pub live: bool,
    pub mask: u64,
    pub slots: Vec<Option<Cap>>,
    /// The derivation index, one entry a slot (links.rs).
    pub links: Vec<super::links::Link>,
}

impl Table {
    /// The table of a dead process: no slots, no class.
    pub const EMPTY: Table = Table { live: false, mask: 0, slots: Vec::new(), links: Vec::new() };

    /// A live table of `capacity` slots, at most `SLOTS`, under class `mask`.
    /// Slot 0 is never used, so `capacity` 1 holds nothing.
    pub fn new(mask: u64, capacity: usize) -> Table {
        let n = if capacity > SLOTS { SLOTS } else { capacity };
        Table { live: true, mask, slots: vec![None; n], links: vec![super::links::Link::NONE; n] }
    }
}

/// What a caller asks of the core. Every handle names a slot in the
/// the table of caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// A derived copy of `src` into the empty `dst`, rights narrowed.
    Copy { src: Handle, dst: Handle, rights: u16 },
    /// As Copy, also setting a badge on an endpoint or notification
    /// capability that has none.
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
    NotMintable,
    ClassDenied,
    ClockExhausted,
    /// The derivation index did not match the parent fields, even rebuilt:
    /// a revoke refused rather than left half done unseen.
    IndexBroken,
}
