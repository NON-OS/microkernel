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

//! The Privacy page reader of the sent ledger: every page taken in order,
//! no more than the ledger holds, and anything refused or foreign read as
//! the network stack not answering.

use nonos_sent_ledger::flow::{By, Dest, Proto};
use nonos_sent_ledger::ledger::{Ledger, CAP};
use nonos_sent_ledger::wire::{page, HEAD, PAGE, RECORD};

use crate::sent::{request, take, Asked, Sent, HDR_LEN, OP_LIST_SENT};

/// net.core answer to `req` from `ledger`, as its reply frames it.
fn answer(ledger: &Ledger, req: &[u8], errno: u16) -> Vec<u8> {
    let start = u32::from_le_bytes(req[HDR_LEN..HDR_LEN + 4].try_into().unwrap());
    let mut body = vec![0u8; HEAD + PAGE * RECORD];
    let n = page(ledger, start as usize, &mut body);
    let mut r = vec![0u8; HDR_LEN];
    r[0..4].copy_from_slice(&req[0..4]);
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&req[6..8]);
    r[8..10].copy_from_slice(&errno.to_le_bytes());
    r[16..20].copy_from_slice(&(n as u32).to_le_bytes());
    r.extend_from_slice(&body[..n]);
    r
}

fn ledger(n: usize, dropped: usize) -> Ledger {
    let mut l = Ledger::new();
    for i in 0..n + dropped {
        let d = Dest { proto: Proto::Tcp, addr: [10, 0, (i >> 8) as u8, i as u8], port: 443 };
        l.note(By::Core, d, 60, i as u64);
    }
    l
}

/// Asks as `sent_probe` does: pages until the reader says it has the last.
fn read_all(l: &Ledger) -> (Sent, usize) {
    let mut sent = Sent::new();
    let mut asked = 0;
    for _ in 0..=CAP / PAGE {
        asked += 1;
        let req = request(sent.count as u32);
        if take(&mut sent, &answer(l, &req, 0)) != Some(true) {
            break;
        }
    }
    (sent, asked)
}

#[test]
fn the_request_names_the_ip_family_op_and_the_start() {
    let r = request(32);
    assert_eq!(&r[0..4], &0x4E49_5034u32.to_le_bytes());
    assert_eq!(u16::from_le_bytes([r[6], r[7]]), OP_LIST_SENT);
    assert_eq!(&r[16..20], &4u32.to_le_bytes());
    assert_eq!(&r[HDR_LEN..], &32u32.to_le_bytes());
}

#[test]
fn every_destination_is_read_once_in_order_at_any_count() {
    for n in [0, 1, PAGE - 1, PAGE, PAGE + 1, CAP - 1, CAP] {
        let l = ledger(n, 0);
        let (sent, asked) = read_all(&l);
        assert_eq!((sent.asked, sent.count, sent.dropped), (Asked::Read, n, 0), "{n}");
        let rows: Vec<_> = sent.rows[..n].iter().map(|r| r.unwrap()).collect();
        assert_eq!(rows, l.entries().copied().collect::<Vec<_>>());
        assert!(sent.rows[n..].iter().all(Option::is_none));
        assert!(asked <= n / PAGE + 1);
    }
}

#[test]
fn a_full_ledger_reads_whole_with_its_drops_said() {
    let (sent, asked) = read_all(&ledger(CAP, 5));
    assert_eq!((sent.count, sent.dropped, asked), (CAP, 5, CAP / PAGE));
}

#[test]
fn a_refused_short_or_foreign_answer_reads_as_no_service() {
    let l = ledger(3, 0);
    let req = request(0);
    let refused = answer(&l, &req, 14);
    let mut foreign = answer(&l, &req, 0);
    foreign[0] ^= 1;
    let mut other_op = answer(&l, &req, 0);
    other_op[6] = 5;
    let whole = answer(&l, &req, 0);
    let short = whole[..HDR_LEN + HEAD + RECORD + 3].to_vec();
    for bad in [refused, foreign, other_op, short, vec![], whole[..HDR_LEN + 5].to_vec()] {
        let mut sent = Sent::new();
        assert_eq!(take(&mut sent, &bad), None);
        assert_eq!(sent.asked, Asked::NoService);
    }
}
