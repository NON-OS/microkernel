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

//! Settings reads whatever the shell answers without panicking, and reads
//! the arrangement whole: its last word says no graphics card draws the
//! desktop, and a cut answer lost it.

use crate::arrange_wire::{encode, Arrangement, ARRANGEMENT_LEN};
use crate::shell_wire::*;

fn reply(status: i32, payload: &[u8]) -> Vec<u8> {
    let mut rx = vec![0u8; HDR_LEN + STATUS_LEN];
    rx[0..4].copy_from_slice(&NDSH_MAGIC.to_le_bytes());
    rx[4..6].copy_from_slice(&NDSH_VERSION.to_le_bytes());
    rx[16..20].copy_from_slice(&((STATUS_LEN + payload.len()) as u32).to_le_bytes());
    rx[20..24].copy_from_slice(&status.to_le_bytes());
    rx.extend_from_slice(payload);
    rx
}

fn no_card() -> [u8; ARRANGEMENT_LEN] {
    let a = Arrangement { outputs: 1, scale_q: 4, no_gpu: true, ..Arrangement::default() };
    encode(&a)
}

#[test]
fn the_arrangement_is_read_whole_with_its_last_word() {
    assert_eq!(ANSWER_MAX, ARRANGEMENT_LEN, "the longest answer is the arrangement");
    let rx = reply(0, &no_card());
    let mut out = [0u8; ARRANGEMENT_LEN];
    assert_eq!(answer(&rx, rx.len() as i64, &mut out), Ok(()));
    assert_eq!(out, no_card());
    assert_eq!(u32::from_le_bytes(out[32..36].try_into().unwrap()), 1, "no graphics card");
}

#[test]
fn an_answer_longer_than_any_is_refused_not_cut() {
    assert_eq!(want(ANSWER_MAX + 1), Err(E_IO));
    let rx = reply(0, &[7u8; ANSWER_MAX + 4]);
    let mut out = [0u8; ANSWER_MAX + 4];
    assert_eq!(answer(&rx, rx.len() as i64, &mut out), Err(E_IO));
    assert_eq!(out, [0u8; ANSWER_MAX + 4], "nothing copied");
}

#[test]
fn a_short_or_failed_answer_is_an_error() {
    let full = reply(0, &no_card());
    let mut out = [0u8; ARRANGEMENT_LEN];
    for got in [-3i64, 0, 23, (full.len() - 1) as i64] {
        assert_eq!(answer(&full, got, &mut out), Err(E_IO), "got {got}");
    }
    let mut bad = full.clone();
    bad[0] ^= 1;
    assert_eq!(answer(&bad, bad.len() as i64, &mut out), Err(E_IO), "not NDSH");
    let refused = reply(-1, &[]);
    assert_eq!(answer(&refused, refused.len() as i64, &mut out), Err(-1), "the status said");
}

#[test]
fn a_count_past_the_buffer_reads_only_what_is_there() {
    let rx = reply(0, &no_card()[..ARRANGEMENT_LEN - 4]);
    let mut out = [0u8; ARRANGEMENT_LEN];
    assert_eq!(answer(&rx, i64::MAX, &mut out), Err(E_IO));
}

#[test]
fn a_body_longer_than_the_shell_reads_is_never_sent_cut() {
    let mut tx = [0u8; HDR_LEN + BODY_MAX];
    assert_eq!(request(0x0009, &[1u8; BODY_MAX + 1], &mut tx), Err(E_IO));
    let n = request(0x000C, &[2u8; 8], &mut tx).unwrap();
    assert_eq!(n, HDR_LEN + 8);
    assert_eq!(u32::from_le_bytes(tx[16..20].try_into().unwrap()), 8);
    assert_eq!(&tx[HDR_LEN..n], &[2u8; 8]);
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}

#[test]
fn no_answer_of_any_shape_panics() {
    let mut rng = Rng(0x5e77_1065);
    for _ in 0..20_000 {
        let len = rng.below(HDR_LEN + STATUS_LEN + ANSWER_MAX + 16);
        let mut rx: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
        if rng.below(2) == 0 && rx.len() >= 4 {
            rx[0..4].copy_from_slice(&NDSH_MAGIC.to_le_bytes());
        }
        if rng.below(2) == 0 && rx.len() >= 24 {
            rx[20..24].fill(0);
        }
        let got = match rng.below(3) {
            0 => len as i64,
            1 => rng.below(200) as i64 - 50,
            _ => i64::MAX,
        };
        let mut out = vec![0u8; rng.below(ANSWER_MAX + 8)];
        let _ = answer(&rx, got, &mut out);
    }
}
