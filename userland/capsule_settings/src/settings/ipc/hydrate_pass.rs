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

//! The one pass that reads every stored value when the panel opens, kept free
//! of IPC so its bound and its report can be proven on the host.

use nonos_policy_proto::E_NOT_READY;

use super::error::IpcError;

/// Which failure a pass reports, the first of the highest: silence, then a
/// kept value policy has not restored yet, then any other.
fn weight(err: IpcError) -> u8 {
    match err {
        IpcError::RecvTimeout => 2,
        IpcError::Status(E_NOT_READY) => 1,
        _ => 0,
    }
}

/// Read each of `fields` with `get` and hand every value read to `store`, in
/// order, returning the first failure. A read that got no reply ends the pass:
/// each one waits out the full reply timeout, so a policy service that has
/// stopped answering would otherwise hold the first paint for one timeout per
/// field. A field the service answered with an error does not stop the rest.
pub fn hydrate_fields<F: Copy, V>(
    fields: &[F],
    mut get: impl FnMut(F) -> Result<V, IpcError>,
    mut store: impl FnMut(F, V),
) -> Option<IpcError> {
    let mut first = None;
    for &field in fields {
        match get(field) {
            Ok(value) => store(field, value),
            Err(err) => {
                if first.is_none_or(|was| weight(err) > weight(was)) {
                    first = Some(err);
                }
                if err == IpcError::RecvTimeout {
                    break;
                }
            }
        }
    }
    first
}

/// What the status strip says after a pass that did not read every value:
/// the values on screen are then defaults, not what the policy service holds.
pub fn hydrate_report(err: IpcError) -> &'static [u8] {
    match err {
        IpcError::RecvTimeout => b"Policy service did not answer - values shown are not stored",
        IpcError::Status(E_NOT_READY) => {
            b"The saved settings are not read yet - those shown are defaults"
        }
        _ => b"Some stored values could not be read - those shown are defaults",
    }
}

/// How long after a pass the policy store did not answer the next one runs.
/// Early in a boot the store is busy restoring settings from the disk; a
/// window opened then showed defaults for as long as it stayed open.
pub const HYDRATE_RETRY_MS: i64 = 3_000;

/// The errors a later pass may not get: silence, and a store that has not
/// put back what an earlier boot kept.
const PASSING: [IpcError; 2] = [IpcError::RecvTimeout, IpcError::Status(E_NOT_READY)];

/// Whether a pass that ended with `err` is final. Any other error the store
/// answered a field with will be its answer the next time too.
pub fn hydrate_final(err: Option<IpcError>) -> bool {
    !err.is_some_and(|e| PASSING.contains(&e))
}

/// Whether `said` is the report of a pass that was to be run once more.
pub fn is_passing_report(said: &[u8]) -> bool {
    PASSING.iter().any(|&e| hydrate_report(e) == said)
}
