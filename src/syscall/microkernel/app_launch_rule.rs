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

//! Whose launch MkAppLaunch admits, pure. Held in kernel_proofs (K.5).

/// How a launch was admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Launch {
    /// AppInstall, or the desktop shell: any listing, the run those of no one.
    Free,
    /// A capsule SERVES pairs with this listing: the run is noted as its
    /// process and ends with it (capsule_linux/served_run.rs).
    Served,
    /// Neither: EPERM.
    Refused,
}

/// A launch of `listing` by a caller that is `free` (AppInstall, or the
/// shell), else that owns the endpoints `owns` answers for. `listings` is
/// SERVES' (registry/serves.rs LISTINGS): a capsule there owned by the caller
/// launches its own listing alone, so the window starts its core and nothing
/// else; whether that core is served is that of MkServeOne, by its listing key.
pub(crate) fn admit_launch(
    free: bool,
    owns: impl Fn(&str) -> bool,
    listing: &str,
    listings: &[(&str, &str)],
) -> Launch {
    if free {
        return Launch::Free;
    }
    match served(&owns, listing, listings, 0) {
        true => Launch::Served,
        false => Launch::Refused,
    }
}

/// Whether a pair from `i` on is one the caller owns and names `listing`.
/// Recursive, not a loop: the extraction cannot translate a `&str` read
/// inside a loop body. The depth is at most the length of `listings`, the
/// compile-time SERVES table.
fn served(
    owns: &impl Fn(&str) -> bool,
    listing: &str,
    listings: &[(&str, &str)],
    i: usize,
) -> bool {
    if i >= listings.len() {
        return false;
    }
    let (capsule, own) = listings[i];
    if owns(capsule) && own == listing {
        return true;
    }
    served(owns, listing, listings, i + 1)
}
