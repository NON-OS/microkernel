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

use nonos_sent_ledger::flow::{read, By, Dest, Proto};
use nonos_sent_ledger::ledger::{Ledger, CAP};
use nonos_sent_ledger::wire::{page, HEAD, PAGE, RECORD};

/// An Ethernet frame carrying IPv4 `proto` to `dst`:`port`, `pad` bytes of
/// payload after the transport ports.
fn ipv4(proto: u8, dst: [u8; 4], port: u16, frag: u16, pad: usize) -> Vec<u8> {
    let mut f = vec![0u8; 14];
    f[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    let mut ip = vec![0u8; 20];
    ip[0] = 0x45;
    ip[6..8].copy_from_slice(&frag.to_be_bytes());
    ip[9] = proto;
    ip[16..20].copy_from_slice(&dst);
    f.extend(ip);
    f.extend([0x30, 0x39]);
    f.extend(port.to_be_bytes());
    f.extend(vec![0u8; pad]);
    f
}

fn arp(target: [u8; 4]) -> Vec<u8> {
    let mut f = vec![0u8; 14 + 28];
    f[12..14].copy_from_slice(&0x0806u16.to_be_bytes());
    f[14 + 24..14 + 28].copy_from_slice(&target);
    f
}

#[test]
fn a_frame_names_its_protocol_address_and_port() {
    let dns = read(&ipv4(17, [9, 9, 9, 9], 53, 0, 8)).unwrap();
    assert_eq!(dns, Dest { proto: Proto::Udp, addr: [9, 9, 9, 9], port: 53 });
    let tls = read(&ipv4(6, [1, 2, 3, 4], 443, 0x4000, 16)).unwrap();
    assert_eq!(tls, Dest { proto: Proto::Tcp, addr: [1, 2, 3, 4], port: 443 });
    assert_eq!(read(&arp([10, 0, 2, 2])).unwrap(), Dest { proto: Proto::Arp, addr: [10, 0, 2, 2], port: 0 });
    // A later fragment carries no ports: its bytes are payload.
    assert_eq!(read(&ipv4(17, [9, 9, 9, 9], 53, 0x00b9, 8)).unwrap().port, 0);
    assert_eq!(read(&ipv4(47, [5, 5, 5, 5], 0, 0, 0)).unwrap().proto, Proto::Ip(47));
    let mut v6 = vec![0u8; 60];
    v6[12..14].copy_from_slice(&0x86ddu16.to_be_bytes());
    assert_eq!(read(&v6).unwrap().proto, Proto::Ether(0x86dd));
}

#[test]
fn a_frame_too_short_reads_as_nothing_and_never_panics() {
    for n in 0..60 {
        let full = ipv4(6, [1, 2, 3, 4], 443, 0, 0);
        let _ = read(&full[..n.min(full.len())]);
        let _ = read(&arp([1, 1, 1, 1])[..n.min(42)]);
    }
    assert_eq!(read(&[0u8; 13]), None);
    let mut bad_ihl = ipv4(6, [1, 2, 3, 4], 443, 0, 0);
    bad_ihl[14] = 0x4f;
    assert_eq!(read(&bad_ihl).unwrap().port, 0);
}

#[test]
fn repeats_to_one_destination_are_one_entry_counted() {
    let mut l = Ledger::new();
    let d = read(&ipv4(17, [9, 9, 9, 9], 53, 0, 8)).unwrap();
    l.note(By::Ip, d, 60, 100);
    l.note(By::Ip, d, 70, 250);
    l.note(By::Dhcp, d, 80, 300);
    let e: Vec<_> = l.entries().copied().collect();
    assert_eq!(e.len(), 2);
    assert_eq!((e[0].by, e[0].frames, e[0].bytes, e[0].first_ms, e[0].last_ms), (By::Ip, 2, 130, 100, 250));
    assert_eq!((e[1].by, e[1].frames), (By::Dhcp, 1));
}

#[test]
fn a_full_ledger_drops_the_destination_sent_to_longest_ago_and_says_so() {
    let mut l = Ledger::new();
    let dest = |i: usize| Dest { proto: Proto::Tcp, addr: [10, 0, (i >> 8) as u8, i as u8], port: 443 };
    for i in 0..CAP {
        l.note(By::Ip, dest(i), 60, 1000 + i as u64);
    }
    // The first is sent to again, so the second is now the stalest.
    l.note(By::Ip, dest(0), 60, 5000);
    l.note(By::Ip, dest(CAP), 60, 6000);
    assert_eq!(l.dropped, 1);
    let held: Vec<_> = l.entries().map(|e| e.dest).collect();
    assert_eq!(held.len(), CAP);
    assert!(held.contains(&dest(0)) && held.contains(&dest(CAP)) && !held.contains(&dest(1)));
}

#[test]
fn pages_hold_every_entry_once_in_the_order_first_sent() {
    let mut l = Ledger::new();
    for i in 0..CAP {
        l.note(By::Ip, Dest { proto: Proto::Udp, addr: [192, 168, 0, i as u8], port: 53 }, 60, (CAP - i) as u64);
    }
    let mut seen = Vec::new();
    let mut start = 0;
    loop {
        let mut out = vec![0u8; HEAD + PAGE * RECORD];
        let n = page(&l, start, &mut out);
        let count = u32::from_le_bytes(out[8..12].try_into().unwrap()) as usize;
        assert_eq!(u32::from_le_bytes(out[0..4].try_into().unwrap()) as usize, CAP);
        assert_eq!(n, HEAD + count * RECORD);
        for r in out[HEAD..n].chunks(RECORD) {
            assert_eq!(&r[8..10], &53u16.to_le_bytes());
            seen.push((r[7], u64::from_le_bytes(r[12..20].try_into().unwrap())));
        }
        if count < PAGE {
            break;
        }
        start += count;
    }
    assert_eq!(seen.len(), CAP);
    assert!(seen.windows(2).all(|w| w[0].1 < w[1].1));
    // A start past the end is an empty page, not a refusal.
    let mut out = vec![0u8; HEAD + PAGE * RECORD];
    assert_eq!(page(&l, 1000, &mut out), HEAD);
}

#[test]
fn every_record_reads_back_as_it_was_counted() {
    use nonos_sent_ledger::wire::{read_head, read_record};
    let mut l = Ledger::new();
    let dests = [
        (By::Core, Dest { proto: Proto::Tcp, addr: [1, 2, 3, 4], port: 443 }),
        (By::Ip, Dest { proto: Proto::Udp, addr: [9, 9, 9, 9], port: 53 }),
        (By::Dhcp, Dest { proto: Proto::Udp, addr: [255, 255, 255, 255], port: 67 }),
        (By::L2, Dest { proto: Proto::Arp, addr: [10, 0, 2, 2], port: 0 }),
        (By::Core, Dest { proto: Proto::Icmp, addr: [8, 8, 4, 4], port: 0 }),
        (By::Core, Dest { proto: Proto::Ip(47), addr: [5, 5, 5, 5], port: 0 }),
        (By::Core, Dest { proto: Proto::Ether(0x86dd), addr: [0; 4], port: 0 }),
    ];
    for (i, (by, d)) in dests.iter().enumerate() {
        l.note(*by, *d, 100 + i, 10 + i as u64);
        l.note(*by, *d, 1 << 20, u64::MAX - i as u64);
    }
    let mut out = vec![0u8; HEAD + PAGE * RECORD];
    let n = page(&l, 0, &mut out);
    assert_eq!(read_head(&out[..n]), Some((dests.len() as u32, 0, dests.len())));
    let back: Vec<_> = out[HEAD..n].chunks(RECORD).map(|r| read_record(r).unwrap()).collect();
    assert_eq!(back, l.entries().copied().collect::<Vec<_>>());
    // A short record, an unknown sender or kind, or an IP number past a byte
    // reads as nothing.
    assert_eq!(read_record(&out[HEAD..HEAD + RECORD - 1]), None);
    for (at, v) in [(0usize, 4u8), (1, 6)] {
        let mut r = out[HEAD..HEAD + RECORD].to_vec();
        r[at] = v;
        assert_eq!(read_record(&r), None);
    }
    let mut r = out[HEAD..HEAD + RECORD].to_vec();
    r[1] = 4;
    r[2..4].copy_from_slice(&300u16.to_le_bytes());
    assert_eq!(read_record(&r), None);
    assert_eq!(read_head(&out[..HEAD - 1]), None);
}
