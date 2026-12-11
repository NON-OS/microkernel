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

//! An ask collected by its asker: applied once approved, or taken back.

use super::lifecycle::{expire, void};
use super::state::{Verdict, ASKS};
use super::widening::{AskError, Widening};
use crate::security::workbench::consent::Consent;
use crate::security::workbench::registry;

/// Apply the approved ask `ticket` of `asker`: the id made for a `Create`,
/// 0 for the rest. Anything but an approval leaves the ask as it is, or
/// gone if it is over.
pub fn apply(asker: u32, ticket: u64) -> Result<u64, AskError> {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    let Some(p) = asks.pending.as_ref() else {
        return Err(AskError::Unknown);
    };
    if p.ticket != ticket || p.asker != asker {
        return Err(AskError::Unknown);
    }
    match p.verdict {
        Verdict::Asking => return Err(AskError::Pending),
        Verdict::Declined => {
            asks.pending = None;
            return Err(AskError::Declined);
        }
        Verdict::Approved { .. } => {}
    }
    let (what, generation) = (p.what, p.generation);
    asks.pending = None;
    asks.misses = 0;
    asks.not_before_ms = 0;
    drop(asks);
    // The one place a Consent is made: the person typed the code of this
    // ask, and the approval has not lapsed.
    let approved = Consent::typed_back();
    let done = match what {
        Widening::Create => registry::create(approved),
        Widening::Grant { id, grants } => {
            registry::grant(id, generation, grants, approved).map(|_| 0)
        }
        Widening::Allow { id, port } => registry::allow(id, generation, port, approved).map(|_| 0),
        Widening::Cred { id, host } => {
            registry::grant_cred(id, generation, host, approved).map(|_| 0)
        }
    };
    done.map_err(AskError::Failed)
}

/// The asker takes its ask back. Allowed to its asker always, and counted
/// as a void like any other, so asking and withdrawing is no way to nag.
pub fn withdraw(asker: u32, ticket: u64) -> Result<(), AskError> {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    match asks.pending.as_ref() {
        Some(p) if p.ticket == ticket && p.asker == asker => {
            void(&mut asks);
            Ok(())
        }
        _ => Err(AskError::Unknown),
    }
}
