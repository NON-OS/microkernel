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
//! The network cards of a boot that leaves the network off, counted held
//! with that reason rather than missing: no network driver starts unless the
//! boot profile carries a network and the person turned it on at setup
//! (boot/handoff/api/setup.rs, network_allowed), so a card no driver took is
//! the choice of this boot, not a fault. Pure, so the rule is held on the
//! host (hwreport_proofs).

use super::rule::Facts;

/// The boot profile carries no network.
pub(super) const PROFILE_OFF: &str = "the network is off: this boot profile carries none";
/// The person left the network off at setup.
pub(super) const SETUP_OFF: &str = "the network is off: it was not turned on at setup";

/// Why this boot lets no network driver start, or None when it does: the
/// profile (`profile`) and the setup choice (`chosen`) both have to allow it.
pub(super) fn off(profile: bool, chosen: bool) -> Option<&'static str> {
    match (profile, chosen) {
        (false, _) => Some(PROFILE_OFF),
        (true, false) => Some(SETUP_OFF),
        (true, true) => None,
    }
}

/// Hold in `f` the network cards no driver took, for `why` (`off`).
pub(super) fn hold_network(f: &mut Facts, why: Option<&'static str>) {
    let Some(why) = why else { return };
    let c = &mut f.network;
    let unclaimed = c.expected.saturating_sub(c.up);
    if unclaimed == 0 {
        return;
    }
    c.expected = c.up;
    c.held = c.held.saturating_add(unclaimed);
    c.held_why = Some(why);
    c.unclaimed_by = None;
}
