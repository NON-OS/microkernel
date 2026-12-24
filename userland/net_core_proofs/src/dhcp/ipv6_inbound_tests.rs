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

//! A router advertisement, a neighbour solicitation and an IPv6 frame of any
//! bytes, handed to net.core's stack (`inbound`): none is parsed, kept or
//! answered, and the work a flood of them costs ends with the poll that
//! takes them, so a network that speaks IPv6 at it neither moves it nor
//! grows what it holds. The `net_ipv6_inbound` fuzz target runs it on any
//! bytes.

use super::inbound::{as_ipv6, take, Taken, MAC};

const NONE: Taken = Taken { sent_v6: 0, sent_other: 0, left: 0, holds_v6: false };

/// ICMPv6 of `icmp_type`, with `body` after its header, from fe80::1 to
/// `dst`, behind its IPv6 header.
fn icmpv6(dst: [u8; 16], icmp_type: u8, body: &[u8]) -> Vec<u8> {
    let mut b = vec![0x60, 0, 0, 0];
    b.extend_from_slice(&((4 + body.len()) as u16).to_be_bytes());
    b.extend_from_slice(&[58, 255, 0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    b.extend_from_slice(&dst);
    b.extend_from_slice(&[icmp_type, 0, 0, 0]);
    b.extend_from_slice(body);
    as_ipv6(&b)
}

fn all_nodes() -> [u8; 16] {
    let mut a = [0u8; 16];
    a[..2].copy_from_slice(&[0xff, 0x02]);
    a[15] = 1;
    a
}

/// A router advertisement with a prefix to take an address from, a source
/// link-layer address, an MTU and `extra` options after them.
fn router_advertisement(extra: &[u8]) -> Vec<u8> {
    let mut ra = vec![64, 0x40, 0x07, 0x08, 0, 0, 0, 0, 0, 0, 0, 0];
    ra.extend_from_slice(&[1, 1, 0x02, 0, 0, 0, 0, 0x01]);
    ra.extend_from_slice(&[5, 1, 0, 0, 0, 0, 0x05, 0xdc]);
    ra.extend_from_slice(&[3, 4, 64, 0xc0, 0, 0, 0x1c, 0x20, 0, 0, 0x0e, 0x10, 0, 0, 0, 0]);
    ra.extend_from_slice(&[0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    ra.extend_from_slice(extra);
    icmpv6(all_nodes(), 134, &ra)
}

/// A neighbour solicitation for fe80::1 and one for this machine's
/// link-local address, with a source link-layer option.
fn neighbour_solicitations() -> Vec<Vec<u8>> {
    let mut me = [0u8; 16];
    me[..2].copy_from_slice(&[0xfe, 0x80]);
    me[8..].copy_from_slice(&[MAC[0] ^ 2, MAC[1], MAC[2], 0xff, 0xfe, MAC[3], MAC[4], MAC[5]]);
    [me, all_nodes()]
        .map(|target| {
            let mut ns = vec![0, 0, 0, 0];
            ns.extend_from_slice(&target);
            ns.extend_from_slice(&[1, 1, 0x02, 0, 0, 0, 0, 0x01]);
            icmpv6(all_nodes(), 135, &ns)
        })
        .to_vec()
}

#[test]
fn a_router_and_its_neighbours_are_not_answered_and_give_nothing() {
    let mut frames = vec![router_advertisement(&[])];
    frames.extend(neighbour_solicitations());
    assert_eq!(take(&frames, 30), NONE);
}

/*
 * Options that claim more than the frame holds, a zero length, an option
 * repeated past any count a parser would keep, and every length the
 * advertisement can be cut to: each frame is taken and nothing follows.
 */
#[test]
fn malformed_advertisements_are_dropped_whole() {
    let mut frames = vec![
        router_advertisement(&[3, 255, 0, 0]),
        router_advertisement(&[1, 0]),
        router_advertisement(&[25, 3, 0, 0].repeat(300)),
        router_advertisement(&[3, 4, 64, 0xc0].repeat(400)),
    ];
    let whole = router_advertisement(&[]);
    frames.extend((0..whole.len()).map(|n| whole[..n].to_vec()));
    assert_eq!(take(&frames, 3), NONE);
}

/// A flood of advertisements and solicitations in one poll: all taken by
/// that poll, nothing left for the next and nothing held after.
#[test]
fn a_flood_ends_with_the_poll_that_takes_it() {
    let mut frames = Vec::new();
    for i in 0..20_000u32 {
        let mut ra = router_advertisement(&i.to_be_bytes());
        ra[6..12].copy_from_slice(&[0x02, 0, (i >> 16) as u8, (i >> 8) as u8, i as u8, 1]);
        frames.push(ra);
    }
    frames.extend(neighbour_solicitations().into_iter().cycle().take(20_000));
    let t = std::time::Instant::now();
    assert_eq!(take(&frames, 1), NONE);
    assert!(t.elapsed().as_secs() < 30, "{:?}", t.elapsed());
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Advertisements with bytes changed, added and taken away at random.
#[test]
fn damaged_ipv6_frames_give_nothing() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let whole = router_advertisement(&[]);
    let frames: Vec<Vec<u8>> = (0..5000)
        .map(|_| {
            let mut f = whole.clone();
            for _ in 0..1 + xorshift(&mut seed) % 8 {
                let at = 14 + (xorshift(&mut seed) as usize) % (f.len() - 13);
                match xorshift(&mut seed) % 3 {
                    0 if at < f.len() => f[at] = xorshift(&mut seed) as u8,
                    1 => f.insert(at, xorshift(&mut seed) as u8),
                    _ if at < f.len() => {
                        f.remove(at);
                    }
                    _ => {}
                }
            }
            f
        })
        .collect();
    assert_eq!(take(&frames, 2), NONE);
}
