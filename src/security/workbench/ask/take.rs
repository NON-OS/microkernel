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

//! Whether the registry would take a widening, checked before the person
//! is asked.

use super::widening::Widening;
use crate::security::dev_roots::check_release;
use crate::security::dev_roots::release_rule::APP_SLOT;
use crate::security::workbench::registry;
use crate::security::workbench::rule::caps::GRANTABLE;
use crate::security::workbench::rule::record::{self, Record};

/// The generation of the workbench if the own rule of the registry would
/// take `what` now, so the person is never asked for a change that would
/// then be refused; 0 for `Create`.
pub(super) fn would_take(what: Widening) -> Option<u64> {
    let standing = |id: u64, ok: &dyn Fn(Record) -> bool| {
        registry::record(id).filter(|r| ok(*r)).map(|r| r.generation)
    };
    match what {
        Widening::Create => Some(0),
        Widening::Grant { id, grants } => {
            standing(id, &|r| record::grant(r, grants, GRANTABLE).is_ok())
        }
        Widening::Allow { id, port } => standing(id, &|r| record::allow(r, port).is_ok()),
        Widening::Cred { id, host } => standing(id, &|r| record::grant_cred(r, host).is_ok()),
        // The registry holds nothing for a release: the answer is the grant.
        Widening::Publish { .. } => Some(0),
        // The root table, held to the same check the syscall made.
        Widening::Enrol { root, caps, .. } => {
            check_release(Some(APP_SLOT), caps, &root).ok().map(|_| 0)
        }
    }
}
