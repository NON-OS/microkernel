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

//! The service's virtual hop behind three relay hops.

use super::vector;

/* Behind three relay hops the service's hop is the fourth, and a cell from
 * it is told apart from one from the rendezvous point. */
#[test]
fn the_virtual_hop_rides_behind_three_relay_hops() {
    use super::super::onion_fixture::chain;
    use crate::circuit::{open, seal, Hop};
    let v = vector();
    let keys: [u8; 128] = v["expanded"].clone().try_into().unwrap();
    let mut client = chain();
    client.push(Hop::onion(&keys));
    let mut relays = chain();

    let mut payload = [0u8; 509];
    payload[0] = 1;
    payload[3..5].copy_from_slice(&1u16.to_be_bytes());
    payload[9..11].copy_from_slice(&4u16.to_be_bytes());
    payload[11..15].copy_from_slice(b":80\0");
    seal(&mut client, 3, &mut payload).expect("hop 3");
    for hop in relays.iter_mut() {
        hop.forward.apply(&mut payload[..]);
    }
    let want: [u8; 509] = v["hop_begin"].clone().try_into().unwrap();
    assert_eq!(payload, want, "the three relays peel down to the service's layer");

    let mut back: [u8; 509] = v["hop_connected"].clone().try_into().unwrap();
    for index in (0..3).rev() {
        relays[index].backward.apply(&mut back[..]);
    }
    assert_eq!(open(&mut client, &mut back).expect("opens").hop, 3);
}
