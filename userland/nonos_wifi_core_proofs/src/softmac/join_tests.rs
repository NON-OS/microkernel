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

//! The shared station joins a WPA2 network through the control op and
//! carries net_core's traffic over CCMP; a wrong passphrase ends with the
//! AP's reason; a network not on the air, or only on a channel the world
//! domain closes, is not found; nothing is transmitted while scanning.

use crate::ap_sim::AA;
use crate::soft::ap::SimAp;
use crate::soft::frames::{from_ds, RSNE_PSK};
use crate::soft::join::{joined, ticks, PASS, SSID};
use crate::soft::rig::rig;
use crate::soft::wire::{code, connect, control, netif, scan_names};
use nonos_wifi_core::dot11::ccmp::encrypt;
use nonos_wifi_core::rsn::TemporalKey;

#[test]
fn a_scan_lists_the_network_without_transmitting() {
    let mut st = rig(SimAp::new(SSID, PASS, 6, &RSNE_PSK));
    ticks(&mut st, 2000);
    assert_eq!(scan_names(&mut st), vec![SSID.to_vec()]);
    assert!(st.radio().unwrap().sent.is_empty(), "the scan only listens");
}

#[test]
fn a_joined_network_carries_net_cores_frames_both_ways() {
    let mut st = joined();
    let link = control(&mut st, 5, &[]);
    assert_eq!((link[0], &link[1..7], &link[8..8 + SSID.len()]), (1, &[0u8; 6][..], SSID));
    assert_eq!(link[8 + SSID.len()], 2, "the AKM: WPA2-PSK");
    let sta = crate::soft::join::sta_of(&st);
    let mut eth = AA.to_vec();
    eth.extend_from_slice(&sta);
    eth.extend_from_slice(&[0x08, 0x00, 0x45, 0x00]);
    assert_eq!(netif(&mut st, 4, &eth).0, 0);
    let ap = &st.radio().unwrap().ap;
    assert_eq!(ap.got.last().unwrap(), &vec![0xaa, 0xaa, 3, 0, 0, 0, 0x08, 0x00, 0x45, 0x00]);
    let Some(TemporalKey::Ccmp128(tk)) = ap.tk else { panic!("keyed for CCMP-128") };
    let down = encrypt(&from_ds(sta, &[0xaa, 0xaa, 3, 0, 0, 0, 0x08, 0x00, 0x99]), 1, &tk).unwrap();
    st.radio_mut().unwrap().inbox.push_back(down);
    ticks(&mut st, 1);
    let (status, rx) = netif(&mut st, 5, &[]);
    assert_eq!(status, 0);
    assert_eq!(&rx[4..], &[sta.as_slice(), &AA, &[0x08, 0x00, 0x99]].concat()[..]);
}

#[test]
fn a_wrong_passphrase_ends_with_the_aps_reason() {
    let mut st = rig(SimAp::new(SSID, PASS, 6, &RSNE_PSK));
    let r = connect(&mut st, SSID, b"not the passphrase", 0);
    assert_eq!((code(&r), u16::from_le_bytes([r[34], r[35]])), (-6, 15));
    assert_eq!(control(&mut st, 5, &[])[0], 0, "no link");
    assert_eq!(st.radio().unwrap().bss, None, "the filter is open again");
}

/// The connect reply's counters: sent, received, data, EAPOL, the first
/// other data frame's control and length, leaving frames, data to us.
fn counters(r: &[u8]) -> [u32; 7] {
    core::array::from_fn(|i| u32::from_le_bytes(r[4 + 4 * i..8 + 4 * i].try_into().unwrap()))
}

#[test]
fn the_connect_reply_counts_what_the_join_saw() {
    let mut st = rig(SimAp::new(SSID, PASS, 6, &RSNE_PSK));
    let r = connect(&mut st, SSID, PASS, 0);
    assert_eq!(counters(&r), [4, 4, 2, 2, 0, 0, 2], "messages 1 and 3, both to us");
    let mut st = rig(SimAp::new(SSID, PASS, 6, &RSNE_PSK));
    let r = connect(&mut st, SSID, b"not the passphrase", 0);
    assert_eq!(counters(&r)[2..], [1, 1, 0, 1, 1], "message 1, then the AP's deauthentication");
}

#[test]
fn a_disassociation_and_other_data_heard_in_a_join_are_counted() {
    let mut ap = SimAp::new(SSID, PASS, 6, &RSNE_PSK);
    let other = [0x02, 0, 0, 0, 0, 0x77];
    let disassoc = [&[0xa0, 0, 0, 0][..], &other, &AA, &AA, &[0, 0, 8, 0]].concat();
    let group = from_ds([0xff; 6], &[0xaa, 0xaa, 3, 0, 0, 0, 0x08, 0x06, 1]);
    let probe = u32::from(u16::from_le_bytes([group[0], group[1]])) | (group.len() as u32) << 16;
    let longer = from_ds([0xff; 6], &[0xaa, 0xaa, 3, 0, 0, 0, 0x08, 0x06, 1, 2, 3]);
    // A control frame, a Block Ack Request, is not data whatever its length.
    let control = [&[0x84, 0, 0, 0][..], &AA, &other, &[0; 4]].concat();
    ap.quirks.before_msg1 = vec![disassoc, group, longer, control];
    let mut st = rig(ap);
    let r = connect(&mut st, SSID, PASS, 0);
    assert_eq!(code(&r), 0, "the join went on");
    let [_, _, data, eapol, first, leaving, to_us] = counters(&r);
    assert_eq!((data, eapol, leaving, to_us), (4, 2, 1, 2), "group data not to us");
    assert_eq!(first, probe, "the first other data frame, kept");
}
