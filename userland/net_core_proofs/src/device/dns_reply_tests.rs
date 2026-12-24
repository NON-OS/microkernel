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

//! The DNS reply check net.core runs on each frame (dns_reply.rs), driven
//! with built frames: a reply is taken only when it answers a query in
//! flight exactly, once, and in time; every other DNS reply is dropped,
//! and frames that are not DNS replies are left alone.

use super::dns_reply::{Noted, Verdict, WINDOW_MS};

const US: [u8; 4] = [10, 0, 2, 15];
const SERVER: [u8; 4] = [10, 0, 2, 3];
const OTHER: [u8; 4] = [10, 0, 2, 4];
const PORT: u16 = 49_152;
const ID: u16 = 0x1234;
const A: u16 = 1;
const AAAA: u16 = 28;

/// The wire form of `name`, in plain labels.
fn wire(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in name.split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out
}

/// A DNS message with one question, and one answer when a response.
fn message(id: u16, response: bool, name: &str, qtype: u16) -> Vec<u8> {
    let mut m = Vec::new();
    m.extend_from_slice(&id.to_be_bytes());
    m.extend_from_slice(&[if response { 0x81 } else { 0x01 }, if response { 0x80 } else { 0 }]);
    m.extend_from_slice(&1u16.to_be_bytes());
    m.extend_from_slice(&u16::from(response).to_be_bytes());
    m.extend_from_slice(&[0, 0, 0, 0]);
    m.extend_from_slice(&wire(name));
    m.extend_from_slice(&qtype.to_be_bytes());
    m.extend_from_slice(&1u16.to_be_bytes());
    if response {
        m.extend_from_slice(&[0xc0, 12]);
        m.extend_from_slice(&qtype.to_be_bytes());
        m.extend_from_slice(&[0, 1, 0, 0, 0, 60, 0, 4, 93, 184, 216, 34]);
    }
    m
}

/// An Ethernet IPv4 UDP frame carrying `payload`.
fn frame(src: [u8; 4], src_port: u16, dst: [u8; 4], dst_port: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![0x52, 0x54, 0, 0x12, 0x34, 0x56, 0x52, 0x55, 0x0a, 0, 2, 2, 0x08, 0x00];
    let total = (20 + 8 + payload.len()) as u16;
    f.extend_from_slice(&[0x45, 0]);
    f.extend_from_slice(&total.to_be_bytes());
    f.extend_from_slice(&[0, 1, 0, 0, 64, 17, 0, 0]);
    f.extend_from_slice(&src);
    f.extend_from_slice(&dst);
    f.extend_from_slice(&src_port.to_be_bytes());
    f.extend_from_slice(&dst_port.to_be_bytes());
    f.extend_from_slice(&((8 + payload.len()) as u16).to_be_bytes());
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(payload);
    f
}

fn query(name: &str, qtype: u16) -> Vec<u8> {
    frame(US, PORT, SERVER, 53, &message(ID, false, name, qtype))
}

fn reply(name: &str, qtype: u16) -> Vec<u8> {
    frame(SERVER, 53, US, PORT, &message(ID, true, name, qtype))
}

/// A table with one query in flight for example.org, type A, sent at 0.
fn one_in_flight() -> Noted {
    let mut noted = Noted::new();
    noted.sent(&query("example.org", A), 0);
    noted
}

#[test]
fn the_reply_to_a_query_in_flight_is_taken() {
    let mut noted = one_in_flight();
    assert_eq!(noted.received(&reply("example.org", A), 10), Verdict::Take);
}

#[test]
fn a_reply_with_another_id_is_dropped() {
    let mut noted = one_in_flight();
    let wrong = frame(SERVER, 53, US, PORT, &message(ID ^ 1, true, "example.org", A));
    assert_eq!(noted.received(&wrong, 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn a_reply_to_another_port_or_from_another_port_is_dropped() {
    let mut noted = one_in_flight();
    let to_other = frame(SERVER, 53, US, PORT + 1, &message(ID, true, "example.org", A));
    assert_eq!(noted.received(&to_other, 10), Verdict::Drop);
    let from_mdns = frame(SERVER, 5353, US, PORT, &message(ID, true, "example.org", A));
    assert_eq!(noted.received(&from_mdns, 10), Verdict::Drop);
    let from_high = frame(SERVER, 5300, US, PORT, &message(ID, true, "example.org", A));
    assert_eq!(noted.received(&from_high, 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn a_reply_from_another_server_is_dropped() {
    let mut noted = one_in_flight();
    let other = frame(OTHER, 53, US, PORT, &message(ID, true, "example.org", A));
    assert_eq!(noted.received(&other, 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn a_reply_for_another_name_or_type_is_dropped() {
    let mut noted = one_in_flight();
    assert_eq!(noted.received(&reply("example.com", A), 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("www.example.org", A), 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", AAAA), 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn a_reply_after_the_lookups_time_is_dropped() {
    let mut noted = one_in_flight();
    assert_eq!(noted.received(&reply("example.org", A), WINDOW_MS + 1), Verdict::Drop);
    let mut noted = one_in_flight();
    assert_eq!(noted.received(&reply("example.org", A), WINDOW_MS), Verdict::Take);
}

#[test]
fn a_second_reply_to_the_same_query_is_dropped() {
    let mut noted = one_in_flight();
    assert_eq!(noted.received(&reply("example.org", A), 10), Verdict::Take);
    assert_eq!(noted.received(&reply("example.org", A), 11), Verdict::Drop);
}

#[test]
fn a_dns_reply_with_nothing_in_flight_is_dropped() {
    let mut noted = Noted::new();
    assert_eq!(noted.received(&reply("example.org", A), 10), Verdict::Drop);
}

#[test]
fn a_query_coming_in_is_not_a_reply() {
    let mut noted = one_in_flight();
    let asked = frame(SERVER, 53, US, PORT, &message(ID, false, "example.org", A));
    assert_eq!(noted.received(&asked, 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn a_malformed_or_cut_reply_is_dropped() {
    let mut noted = one_in_flight();
    let whole = reply("example.org", A);
    for cut in [14 + 20 + 4, 14 + 20 + 8 + 6, 14 + 20 + 8 + 12 + 5] {
        let mut short = whole[..cut].to_vec();
        let total = (cut - 14) as u16;
        short[16..18].copy_from_slice(&total.to_be_bytes());
        assert_eq!(noted.received(&short, 10), Verdict::Drop, "cut at {cut}");
    }
    let mut pointer = whole.clone();
    pointer[14 + 20 + 8 + 12] = 0xc0;
    assert_eq!(noted.received(&pointer, 10), Verdict::Drop);
    let mut two = whole.clone();
    two[14 + 20 + 8 + 5] = 2;
    assert_eq!(noted.received(&two, 10), Verdict::Drop);
    let mut long = whole.clone();
    long[16..18].copy_from_slice(&u16::MAX.to_be_bytes());
    assert_eq!(noted.received(&long, 10), Verdict::Drop);
    assert_eq!(noted.received(&whole, 20), Verdict::Take);
}

#[test]
fn a_fragment_of_a_reply_is_dropped() {
    let mut noted = one_in_flight();
    let mut first = reply("example.org", A);
    first[14 + 6] = 0x20;
    assert_eq!(noted.received(&first, 10), Verdict::Drop);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn frames_that_are_not_dns_replies_are_left_alone() {
    let mut noted = one_in_flight();
    let app = frame(OTHER, 443, US, 40_000, b"not dns at all");
    assert_eq!(noted.received(&app, 10), Verdict::Pass);
    let mut tcp = reply("example.org", A);
    tcp[14 + 9] = 6;
    assert_eq!(noted.received(&tcp, 10), Verdict::Pass);
    let mut arp = reply("example.org", A);
    arp[12..14].copy_from_slice(&[0x08, 0x06]);
    assert_eq!(noted.received(&arp, 10), Verdict::Pass);
    let mut later = frame(OTHER, 53, US, PORT, b"tail");
    later[14 + 6..14 + 8].copy_from_slice(&[0, 4]);
    assert_eq!(noted.received(&later, 10), Verdict::Pass);
    assert_eq!(noted.received(&[0u8; 8], 10), Verdict::Pass);
    assert_eq!(noted.received(&reply("example.org", A), 20), Verdict::Take);
}

#[test]
fn only_a_query_leaving_for_port_53_is_noted() {
    let mut noted = Noted::new();
    noted.sent(&frame(US, PORT, SERVER, 5353, &message(ID, false, "example.org", A)), 0);
    noted.sent(&frame(US, PORT, SERVER, 53, &message(ID, true, "example.org", A)), 0);
    assert_eq!(noted.received(&reply("example.org", A), 10), Verdict::Drop);
}

#[test]
fn two_queries_in_flight_are_each_answered_once() {
    let mut noted = Noted::new();
    noted.sent(&query("example.org", A), 0);
    let other_port = 49_153;
    noted.sent(&frame(US, other_port, SERVER, 53, &message(7, false, "nonos.org", AAAA)), 5);
    let second = frame(SERVER, 53, US, other_port, &message(7, true, "nonos.org", AAAA));
    assert_eq!(noted.received(&second, 10), Verdict::Take);
    assert_eq!(noted.received(&reply("example.org", A), 10), Verdict::Take);
    assert_eq!(noted.received(&second, 11), Verdict::Drop);
}

#[test]
fn a_full_table_makes_way_with_its_oldest_query() {
    use super::dns_reply::NOTED_MAX;
    let mut noted = Noted::new();
    let kept = frame(US, 49_999, SERVER, 53, &message(9, false, "kept.org", A));
    noted.sent(&kept, 5);
    noted.sent(&query("example.org", A), 0);
    for i in 0..NOTED_MAX as u16 - 1 {
        let q = frame(US, 50_000 + i, SERVER, 53, &message(i, false, "nonos.org", A));
        noted.sent(&q, 6 + i64::from(i));
    }
    assert_eq!(noted.received(&reply("example.org", A), 100), Verdict::Drop);
    let r = frame(SERVER, 53, US, 49_999, &message(9, true, "kept.org", A));
    assert_eq!(noted.received(&r, 100), Verdict::Take);
    let newest = NOTED_MAX as u16 - 2;
    let r = frame(SERVER, 53, US, 50_000 + newest, &message(newest, true, "nonos.org", A));
    assert_eq!(noted.received(&r, 100), Verdict::Take);
}

#[test]
fn the_window_is_the_lookups_own_limit() {
    let lookups = include_str!("../../../capsule_net_core/src/server/handlers/dns/lookups.rs");
    assert!(lookups.contains(&format!("TIMEOUT_MS: i64 = {WINDOW_MS};")), "lookups.rs TIMEOUT_MS");
}

#[test]
fn net_core_shows_each_frame_to_the_check() {
    let tx = include_str!("../../../capsule_net_core/src/device/tx_token.rs");
    assert!(tx.contains("crate::device::dns_gate::sent(&buf);"));
    let rx = include_str!("../../../capsule_net_core/src/device/receive.rs");
    assert!(rx.contains("dns_gate::admit(&"));
}
