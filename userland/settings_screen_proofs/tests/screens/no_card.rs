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

//! With no network card NØNOS can start, the Network page says so, not that
//! it is waiting for an address.

use settings_screen_proofs::settings::ui::live_net::NO_CARD;
use settings_screen_proofs::wifi::lease_read::decode;
use settings_screen_proofs::wifi::NetStatus;

fn body(state: u8) -> [u8; 22] {
    let mut b = [0u8; 22];
    b[0] = state;
    b
}

/*
 * net.core reported no card as "not bound", and the page said "No address",
 * as if a lease were on its way. It now reports state 0.
 */
#[test]
fn a_status_of_no_card_reads_as_no_card_not_as_waiting() {
    assert!(decode(&body(0)) == NetStatus::NoCard);
    assert!(decode(&body(1)) == NetStatus::Unbound { port: 0 });
    assert!(matches!(decode(&body(3)), NetStatus::Bound { .. }));
    assert_eq!(NO_CARD, "No network card NØNOS can start on this computer");
    assert!(NO_CARD.len() <= 72, "the row holds 72 bytes");
}
