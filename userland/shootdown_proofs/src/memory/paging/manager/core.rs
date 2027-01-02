// NONOS Operating System (AGPL-3.0-or-later)
use std::collections::BTreeMap;

use crate::memory::addr::PhysAddr;

pub struct Space {
    pub cr3_value: PhysAddr,
}

pub struct PagingManager {
    pub(crate) address_spaces: BTreeMap<u32, Space>,
}

impl PagingManager {
    /// A manager that keeps the one space, `OTHER`.
    pub fn one_space() -> Self {
        Self { address_spaces: [(OTHER, Space { cr3_value: PhysAddr::new(0) })].into() }
    }
}

/// A space this CPU does not run.
pub const OTHER: u32 = 9;
