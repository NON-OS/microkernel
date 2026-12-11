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

//! The sealed-tests calls and the Sealed log, for fixed inputs, held equal
//! to tests/fixtures/sealed_calls.txt; nox/package/contracts SealParity
//! test holds abi.encodeCall and the encoding of the event to the same file.
//! A juror reads its wrap from that log and from nothing looser.

use nonos_nox_work::abi::{encode, Arg};
use nonos_nox_work::{seal, set_seal_key, vault_commit, Sealed, SEALED_TOPIC};

mod host;

const FIXTURE: &str = include_str!("fixtures/sealed_calls.txt");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn jurors() -> [[u8; 32]; 5] {
    core::array::from_fn(|i| [0xa0 + i as u8; 32])
}

fn keys() -> [[u8; 32]; 5] {
    core::array::from_fn(|i| if i == 3 { [0; 32] } else { [0xb0 + i as u8; 32] })
}

/// Seat 3 has no key, so its wrap is empty.
fn wraps() -> [Vec<u8>; 5] {
    core::array::from_fn(|i| if i == 3 { Vec::new() } else { vec![0xc0 + i as u8; 80] })
}

fn log_data() -> Vec<u8> {
    let w = wraps();
    let refs: [&[u8]; 5] = core::array::from_fn(|i| w[i].as_slice());
    let args: Vec<Arg> =
        jurors().into_iter().chain(keys()).map(Arg::Word).chain([Arg::BytesN(&refs)]).collect();
    encode([0; 4], &args)[4..].to_vec()
}

fn topics() -> [[u8; 32]; 3] {
    [SEALED_TOPIC, [0x99; 32], [0x77; 32]]
}

#[test]
fn the_calls_and_the_log_are_the_contracts() {
    let w = wraps();
    let refs: [&[u8]; 5] = core::array::from_fn(|i| w[i].as_slice());
    let lines = [
        ("set_seal_key", set_seal_key(&[0xa0; 32], &[0xb0; 32])),
        ("seal", seal(&[0x99; 32], &[0x77; 32], &refs)),
        ("sealed_topic", SEALED_TOPIC.to_vec()),
        ("sealed_data", log_data()),
        ("vault_commit", vault_commit(&host::Host, &[0x99; 32], &[0x55; 32], &[0x66; 32]).to_vec()),
    ];
    let want: String = lines.iter().map(|(n, b)| format!("{n} {}\n", hex(b))).collect();
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}

#[test]
fn a_juror_finds_its_own_wrap_and_a_keyless_seat_has_none() {
    let s = Sealed::from_log(&topics(), &log_data()).unwrap();
    assert_eq!(
        (s.bounty_id, s.panel_id, s.jurors, s.keys),
        ([0x99; 32], [0x77; 32], jurors(), keys())
    );
    assert_eq!(s.wrap_for(&[0xa2; 32]), Some(&[0xc2u8; 80][..]));
    assert_eq!(s.wrap_for(&[0xa3; 32]), None, "the keyless seat");
    assert_eq!(s.wrap_for(&[0xee; 32]), None, "not on this panel");
}

#[test]
fn any_other_log_is_no_reading() {
    let (t, d) = (topics(), log_data());
    assert!(Sealed::from_log(&[[0; 32], t[1], t[2]], &d).is_none(), "another event");
    assert!(Sealed::from_log(&t[..2], &d).is_none(), "a topic short");
    assert!(Sealed::from_log(&t, &d[..d.len() - 1]).is_none(), "cut");
    assert!(Sealed::from_log(&t, &[d.as_slice(), &[0; 32]].concat()).is_none(), "trailing");
    let bent = |at: usize, v: u8| {
        let mut b = d.clone();
        b[at] ^= v;
        Sealed::from_log(&t, &b)
    };
    assert!(bent(32 * 10 + 31, 0x20).is_none(), "the bytes[5] offset");
    assert!(bent(32 * 11 + 31, 0x20).is_none(), "seat 0's offset");
    assert!(bent(32 * 16 + 31, 0x01).is_none(), "seat 0's length");
    // The 80 bytes of Seat 0 end 16 bytes into its third word; the rest is pad.
    assert!(bent(32 * 17 + 80, 0x01).is_none(), "a pad byte");
    assert!(bent(32 * 17, 0x01).is_some(), "a wrap byte is the wrap's business");
}
