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

use super::enrol::enrolled;
use super::lifecycle::{expire, void_as};
use super::publish::binds;
use super::record::record;
use super::state::{Verdict, ASKS};
use super::widening::{AskError, Widening};
use crate::security::workbench::consent::Consent;
use crate::security::workbench::registry;

/// Apply the approved ask `ticket` of `asker`: the id made for a `Create`,
/// 0 for the rest. Anything but an approval leaves the ask as it is, or
/// gone if it is over. A publish ask is collected by `apply_publish` alone,
/// an enrol ask by `apply_enrol` (enrol.rs).
pub fn apply(asker: u32, ticket: u64) -> Result<u64, AskError> {
    collect(asker, ticket, &|w| !matches!(w, Widening::Publish { .. } | Widening::Enrol { .. }))
}

/// Collect the publish ask `ticket` of `asker`, with the digest and nonce
/// the keyring is about to sign for: 0 once, and only when both are the
/// ones asked with. Any other pair ends the ask as refused.
pub fn apply_publish(
    asker: u32,
    ticket: u64,
    digest: &[u8; 32],
    nonce: &[u8; 16],
) -> Result<u64, AskError> {
    collect(asker, ticket, &|w| match w {
        Widening::Publish { digest: d, nonce: n, .. } => binds(&d, &n, digest, nonce),
        _ => false,
    })
}

/// The one way an answer is collected; `fits` says whether the ask is the
/// kind, and for a publish the exact release, this caller may collect.
pub(super) fn collect(
    asker: u32,
    ticket: u64,
    fits: &dyn Fn(Widening) -> bool,
) -> Result<u64, AskError> {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    let Some(p) = asks.pending.as_ref() else {
        return Err(AskError::Unknown);
    };
    if p.ticket != ticket || p.asker != asker {
        return Err(AskError::Unknown);
    }
    if !fits(p.what) {
        void_as(&mut asks, "refused: collected for another release");
        return Err(AskError::Declined);
    }
    match p.verdict {
        Verdict::Asking => return Err(AskError::Pending),
        Verdict::Declined => {
            record(p, "declined");
            asks.pending = None;
            return Err(AskError::Declined);
        }
        // An enrol ask is recorded once, with what the table did with it.
        Verdict::Approved { .. } if matches!(p.what, Widening::Enrol { .. }) => {}
        Verdict::Approved { .. } => record(p, "approved"),
    }
    let (what, generation, app, app_len) = (p.what, p.generation, p.host, p.host_len);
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
        // Consumed by this answer: nothing stands for the rest of the boot.
        Widening::Publish { .. } => Ok(0),
        Widening::Enrol { release, root, caps } => {
            let pin = (release, root, caps);
            return enrolled(&app[..app_len], pin, approved, asker);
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
            void_as(&mut asks, "withdrawn");
            Ok(())
        }
        _ => Err(AskError::Unknown),
    }
}
