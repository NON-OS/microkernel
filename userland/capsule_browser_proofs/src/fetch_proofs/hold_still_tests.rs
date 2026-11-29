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

//! The status line's words while a network connects: how far it has got,
//! and that Tor is unavailable and why.

use crate::browser::net::mixnet::status::{read, Progress};
use crate::browser::net::mixnet::{still, Heard, Network};

#[test]
fn the_status_line_says_how_far_the_network_has_got() {
    let building =
        Heard::Known(Progress { ready: false, step: 5, steps: 5, silent: None, unavailable: None });
    assert_eq!(
        still(Network::Tor, Some(building)).as_deref(),
        Some("Tor is still building its circuit (step 5 of 5)")
    );
    let relays =
        Heard::Known(Progress { ready: false, step: 2, steps: 5, silent: None, unavailable: None });
    assert_eq!(
        still(Network::Tor, Some(relays)).as_deref(),
        Some("Tor is still fetching the list of relays (step 2 of 5)")
    );
    let parked =
        Heard::Known(Progress { ready: false, step: 1, steps: 2, silent: None, unavailable: None });
    assert_eq!(
        still(Network::Nym, Some(parked)).as_deref(),
        Some("Nym is still waiting for net.nym to start (step 1 of 2)")
    );
    assert!(still(Network::Nym, Some(Heard::Busy)).is_some_and(|l| l.contains("mixnet session")));
    let ready =
        Heard::Known(Progress { ready: true, step: 5, steps: 5, silent: None, unavailable: None });
    assert_eq!(still(Network::Tor, Some(ready)), None);
    assert_eq!(still(Network::Tor, Some(Heard::Unknown)), None);
}

#[test]
fn the_status_line_says_tor_is_unavailable_and_why() {
    let gone = read(&[3, 2, 0, 4, 5, 2, 5]).map(Heard::Known);
    let said = still(Network::Tor, gone).expect("said");
    assert_eq!(said, "Tor is unavailable: no guard relay could be reached");
    let stale = read(&[3, 2, 0, 1, 5, 2, 6]).map(Heard::Known);
    assert_eq!(
        still(Network::Tor, stale).expect("said"),
        "Tor is unavailable: its directory has expired and no newer one could be fetched"
    );
}
