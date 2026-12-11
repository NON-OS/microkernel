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

//! An enrol ask collected by the store that made it, and applied: the
//! release root the strip showed, pinned to the caps and app it showed, and
//! recorded once with what the table did with it.

use super::apply::collect;
use super::publish::MAX_APP;
use super::widening::{AskError, Widening};
use crate::security::dev_roots::{enrol_release, record_release, Pin};
use crate::security::workbench::consent::Consent;

/// Collect the enrol ask `ticket` of `asker`: its slot once enrolled. The
/// caller names nothing here: the kernel enrols what it held and showed.
pub fn apply_enrol(asker: u32, ticket: u64) -> Result<u64, AskError> {
    collect(asker, ticket, &|w| matches!(w, Widening::Enrol { .. }))
}

/// Enrol `root` for the release `release` of `app` holding `caps`, spending
/// the approval; one audit record either way.
pub(super) fn enrolled(
    app: &[u8],
    (release, root, caps): (u64, [u8; 32], u64),
    approved: Consent,
    asker: u32,
) -> Result<u64, AskError> {
    let n = app.len().min(MAX_APP);
    let mut pin = Pin { caps, release, app: [0; MAX_APP], app_len: n as u8 };
    pin.app[..n].copy_from_slice(&app[..n]);
    match enrol_release(root, pin, approved) {
        Ok(slot) => {
            record_release(pin.app(), release, &root, caps, "approved, enrolled", Some(asker));
            Ok(u64::from(slot))
        }
        Err(e) => {
            record_release(pin.app(), release, &root, caps, "approved, not enrolled", Some(asker));
            Err(AskError::Enrol(e))
        }
    }
}
