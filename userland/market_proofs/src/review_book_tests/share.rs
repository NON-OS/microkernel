// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pages of the reviews written here that the City is handed: every
//! record once, in order, none past the room of one answer.

use nonos_market_proto::{parse_share_answer, share_answer};

use super::share_page::{page, HEAD};

fn records(lens: &[usize]) -> Vec<Vec<u8>> {
    lens.iter().enumerate().map(|(i, &n)| vec![i as u8; n]).collect()
}

#[test]
fn pages_hand_over_every_record_once_in_order() {
    let all = records(&[300, 500, 120, 900, 64, 700]);
    let refs: Vec<&[u8]> = all.iter().map(|r| &r[..]).collect();
    for room in [HEAD + 2 + 900, 1500, 2500, 1 << 16] {
        let (mut from, mut got) = (0, Vec::new());
        while from < refs.len() {
            let shown = page(&refs, from, room);
            assert!(!shown.is_empty(), "room {room}: a page with no record from {from}");
            let body = share_answer(refs.len(), &shown).unwrap();
            assert!(body.len() <= room, "room {room}: {} bytes", body.len());
            let (total, read) = parse_share_answer(&body).unwrap();
            assert_eq!(total, refs.len());
            from += read.len();
            got.extend(read.into_iter().map(<[u8]>::to_vec));
        }
        assert_eq!(got, all, "room {room}");
    }
}

#[test]
fn past_the_end_or_with_no_room_a_page_is_empty() {
    let all = records(&[10, 10]);
    let refs: Vec<&[u8]> = all.iter().map(|r| &r[..]).collect();
    assert!(page(&refs, 2, 1 << 16).is_empty());
    assert!(page(&refs, usize::MAX, 1 << 16).is_empty());
    assert!(page(&refs, 0, HEAD + 11).is_empty(), "one byte short of the first");
    assert_eq!(page(&refs, 0, HEAD + 12).len(), 1);
}
