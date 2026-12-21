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

//! Admitted copies (A1.1): every program the spawn gate proved this boot,
//! by the measurement it verified, with what its admission granted, so a
//! process may start a copy of itself from its ELF alone (MkProcSpawn copy
//! form, from_vfs/load/copy_child.rs). The rules are pure (table.rs,
//! copy_rule.rs, held by kernel_proofs); this keeps the one table.

pub(crate) mod copy_rule;
mod live;
mod table;

use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;

use crate::security::capsule_attest::MeasuredImage;

pub(crate) use copy_rule::{admit_copy, label_admitted, Parent, Refused};
pub(crate) use live::{live_copies, take, COPY_PREFIX};
use table::{Recorded, Table};

/// What a proved admission granted, kept for its copies.
#[derive(Clone)]
pub(crate) struct Admission {
    /// The caps the program was installed with.
    pub installed: u64,
    /// The required caps of its manifest: a parent without one starts no copy.
    pub required: u64,
    /// The namespace of its manifest, which a copy is recorded under.
    pub namespace_hash: [u8; 32],
    /// Its namespace is that of a tool, which a copy is recorded with too.
    pub tool_namespace: bool,
    /// Its namespace has a tool tree, so a copy is masked as the program.
    pub tree: bool,
    /// The services its manifest lets it send to, which bind a copy too.
    pub ipc_peers: Option<Arc<[String]>>,
}

static ADMITTED: Mutex<Table<Admission>> = Mutex::new(Table::new());

/// Kept under `measured`, the gate measurement of the whole ELF,
/// unless the first admission of that measurement is already held.
pub(crate) fn record(measured: [u8; 32], admitted: Admission) {
    let mut table = ADMITTED.lock();
    if table.record(measured, admitted) == Recorded::Full {
        let line =
            alloc::format!("[ADMITTED-COPIES] full at {}: no copy of this program", table.len());
        crate::sys::serial::println(line.as_bytes());
    }
}

/// The admission of the program `image` is.
pub(crate) fn find(image: &MeasuredImage<'_>) -> Option<Admission> {
    ADMITTED.lock().find(image.digest()).cloned()
}
