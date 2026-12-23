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

use settings_screen_proofs::settings::ui::live_net::{
    NOT_ANSWERING, NO_CARD, NO_LEASE, NO_NETWORK, WAITING_ADDRESS, WAITING_LINK,
};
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

fn bound_to(state: u8, port: u32) -> [u8; 22] {
    let mut b = body(state);
    b[18..22].copy_from_slice(&port.to_le_bytes());
    b
}

/*
 * Waiting for a link, waiting for an address, and a network that gave none
 * all read as "No address". Each now reads as what it is.
 */
#[test]
fn waiting_for_a_link_for_an_address_and_no_lease_read_apart() {
    assert!(decode(&bound_to(1, 0)) == NetStatus::Unbound { port: 0 });
    assert!(decode(&bound_to(1, 7)) == NetStatus::Unbound { port: 7 });
    assert!(decode(&bound_to(2, 7)) == NetStatus::NoLease { port: 7 });
    for said in [WAITING_LINK, WAITING_ADDRESS, NO_LEASE, NOT_ANSWERING, NO_NETWORK, NO_CARD] {
        assert!(said.len() <= 72, "the row holds 72 bytes: {said}");
        assert!(!said.contains("No address"), "{said}");
    }
    assert_ne!(WAITING_LINK, WAITING_ADDRESS);
}

/*
 * "Not responding" did not say what, and "Offline" read as a cable pulled
 * on a boot with no network at all. Each state of the page says what it is,
 * in words and not in a protocol's terms.
 */
#[test]
fn every_network_state_is_said_in_plain_words() {
    for said in [WAITING_LINK, WAITING_ADDRESS, NO_LEASE, NOT_ANSWERING, NO_NETWORK, NO_CARD] {
        let low = said.to_lowercase();
        for jargon in ["dhcp", "lease", "dns", "ipc", "errno", "timeout", "offline", "responding"] {
            assert!(!low.contains(jargon), "{said}: {jargon}");
        }
        assert!(!said.chars().any(|c| c.is_ascii_digit()), "{said}");
    }
}

/*
 * The block of each app's network told how an app on Nym or Tor leaves, but
 * not which apps may reach the network at all. It now says so first.
 */
#[test]
fn the_apps_block_says_which_apps_can_use_the_network() {
    use settings_screen_proofs::settings::schema::blocks::network::{APPS_NOTE, NETWORK};
    assert!(APPS_NOTE.starts_with("Every app that is turned on can use the network."));
    let block = NETWORK.iter().find(|b| b.title == "Each app's network").expect("the block");
    assert_eq!(block.note, Some(APPS_NOTE));
}

/// The status block says IPv6 is not used, in words a person reads without
/// knowing what a stack is.
#[test]
fn the_status_block_says_ipv6_is_not_supported_yet() {
    use settings_screen_proofs::settings::schema::blocks::network::{NETWORK, STATUS_NOTE};
    assert!(STATUS_NOTE.ends_with("This system uses IPv4; IPv6 isn't supported yet."));
    let block = NETWORK.iter().find(|b| b.title == "Network status").expect("the block");
    assert_eq!(block.note, Some(STATUS_NOTE));
}
