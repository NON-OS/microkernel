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

//! Taking a verified consensus and starting to join microdescriptors onto it.

use super::availability::Why;
use super::dir_consensus::{sweep, Fetched};
use super::state::{Bootstrap, Manager};

/*
 * A Tor consensus is 829 KB as served and 3.4 MB inflated. Retrying one
 * that just failed on the very next turn re-downloads all of it, and a boot that
 * could not reach a quorum did that thirty six times. The wait is longer than the
 * bootstrap's because the thing being waited for is slower: another authority
 * becoming reachable, not a DHCP lease landing. In the manager's whole-second
 * clock this is five seconds; it was written as 5000 against that clock and
 * waited eighty three minutes.
 */
const RETRY_SECONDS: u64 = 5;

/*
 * A signed consensus this client cannot use will not stop being served within
 * minutes. Ten minutes between asks keeps a megabyte a time off the wire while
 * still noticing an authorities' mistake being put right well inside one
 * consensus period.
 */
const OUTDATED_RETRY_SECONDS: u64 = 600;

pub(super) fn load(state: &mut Manager, now: u64) {
    let doc = match sweep(state, now) {
        None => return,
        Some(Fetched::Doc(doc)) => {
            state.outdated = false;
            doc
        }
        Some(Fetched::Unheld(missing)) => {
            /* Back for the certificates it named and the client lacks; the
             * relays in hand keep serving meanwhile if this is a refresh. */
            state.refetch = missing;
            state.bootstrap = Bootstrap::Cold;
            state.retry_after = now.saturating_add(RETRY_SECONDS);
            return;
        }
        Some(Fetched::Outdated) => {
            state.outdated = true;
            state.last = Some(Why::Outdated);
            /* Nothing is installed: the relays in hand, if this is a refresh,
             * serve until their own consensus runs out and no further. */
            state.retry_after = now.saturating_add(OUTDATED_RETRY_SECONDS);
            return;
        }
        Some(Fetched::Expired) => {
            state.last = Some(Why::Stale);
            state.retry_after = now.saturating_add(RETRY_SECONDS);
            return;
        }
        Some(Fetched::Nothing) => {
            state.retry_after = now.saturating_add(RETRY_SECONDS);
            return;
        }
    };
    super::dir_install::install(state, doc, now);
}
