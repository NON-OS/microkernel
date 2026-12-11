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
//! Frames and addresses: every kind reads back as written and fits one
//! mixnet payload, and a byte more or less is never the same frame; an address goes to hex and back, pasted
//! with spaces or not, and a peer is the hash of its address.

use city_agora::*;

fn addr(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n + 1; 32], gateway: [n + 2; 32] }
}

fn every_kind() -> Vec<Frame> {
    let bodies = vec![
        Body::Hello {
            from: addr(1),
            log_id: [9; 16],
            records: 812,
            name: String::from("harbour city"),
        },
        Body::VisitAsk { from: addr(4), log_id: [9; 16], offset: 4096 },
        Body::VisitPart { log_id: [9; 16], offset: 4096, total: 9000, data: vec![7; PART_MAX] },
        Body::VisitRefused { log_id: [9; 16] },
        Body::Message { from: addr(7), text: String::from("ni hao, from the harbour") },
        Body::Review { from: addr(8), record: vec![b'N'; RECORD_MAX] },
    ];
    bodies.into_iter().enumerate().map(|(i, body)| Frame { request: 40 + i as u32, body }).collect()
}

#[test]
fn every_kind_reads_back_and_fits_one_payload() {
    for f in every_kind() {
        let bytes = f.encode().unwrap();
        assert!(bytes.len() <= MAX_FRAME);
        assert_eq!(decode(&bytes), Ok(f.clone()));
        let mut longer = bytes.clone();
        longer.push(0);
        assert_ne!(decode(&longer), Ok(f.clone()), "a byte more is another frame or none");
        assert_ne!(decode(&bytes[..bytes.len() - 1]), Ok(f.clone()), "a byte less too");
    }
}

#[test]
fn what_would_not_fit_is_refused_before_it_is_sent() {
    let text = "a".repeat(TEXT_MAX + 1);
    assert_eq!(
        Frame { request: 1, body: Body::Message { from: addr(1), text } }.encode(),
        Err(FrameError::TooLong)
    );
    let data = vec![0; PART_MAX + 1];
    let part = Body::VisitPart { log_id: [0; 16], offset: 0, total: 1, data };
    assert_eq!(Frame { request: 1, body: part }.encode(), Err(FrameError::TooLong));
    let message = Frame { request: 1, body: Body::Message { from: addr(1), text: "ok".into() } };
    let mut bad = message.encode().unwrap();
    let n = bad.len();
    bad[n - 2..].copy_from_slice(&[0xFF, 0xFE]);
    assert_eq!(decode(&bad), Err(FrameError::NotUtf8), "text that is not UTF-8 is refused");
}

#[test]
fn a_frame_that_is_not_ncty_v1_is_refused() {
    let good = every_kind()[1].encode().unwrap();
    let mut magic = good.clone();
    magic[0] = b'X';
    assert_eq!(decode(&magic), Err(FrameError::BadMagic));
    let mut version = good.clone();
    version[4] = 2;
    assert_eq!(decode(&version), Err(FrameError::BadVersion));
    for at in [6, 7] {
        let mut reserved = good.clone();
        reserved[at] = 1;
        assert_eq!(decode(&reserved), Err(FrameError::BadVersion));
    }
    let mut kind = good.clone();
    kind[5] = 77;
    assert_eq!(decode(&kind), Err(FrameError::UnknownKind));
    assert_eq!(decode(&good[..good.len() - 1]), Err(FrameError::Short));
    let mut trailing = good;
    trailing.push(1);
    assert_eq!(decode(&trailing), Err(FrameError::TrailingBytes));
}

#[test]
fn an_address_goes_to_hex_and_back() {
    let a = addr(0x3c);
    let hex = a.to_hex();
    assert_eq!(hex.len(), 192);
    assert_eq!(Address::from_hex(&hex), Some(a));
    let pasted: String = hex
        .as_bytes()
        .chunks(48)
        .map(|c| format!("{}\n  ", std::str::from_utf8(c).unwrap()))
        .collect();
    assert_eq!(Address::from_hex(&pasted), Some(a));
    assert_eq!(Address::from_hex(&hex[1..]), None);
    assert_eq!(Address::from_hex(&hex.replace('3', "g")), None);
    assert_eq!(a.peer(), nonos_hash::sha256(&a.bytes()));
    assert_ne!(a.peer(), addr(0x3d).peer());
}

#[test]
fn every_frame_error_says_something_of_its_own() {
    use FrameError::*;
    let all = [Short, BadMagic, BadVersion, UnknownKind, TooLong, TrailingBytes, NotUtf8];
    for (i, a) in all.iter().enumerate() {
        assert!(all[i + 1..].iter().all(|b| b.says() != a.says()), "{a:?}");
    }
}
