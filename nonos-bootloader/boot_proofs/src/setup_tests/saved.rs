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

//! The saved record: damaged, cut short, changed, put back or moved, it is
//! refused, and refusing is all that ever goes wrong.

use sha2::{Digest, Sha256};

use super::Bytes;
use crate::handoff::types::setup::{Choices, CHOICES, DEFAULTS, LIMITS, NETWORK};
use crate::setup::saved::*;

/// A machine whose TPM seals under `key` and counts.
#[derive(Clone)]
struct Tpm {
    present: bool,
    answers: bool,
    key: u8,
    count: u64,
}

const GOOD: Tpm = Tpm { present: true, answers: true, key: 1, count: 41 };
const NONE: Tpm = Tpm { present: false, answers: false, key: 0, count: 0 };

impl Keeper for Tpm {
    fn has_tpm(&self) -> bool {
        self.present
    }
    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]> {
        assert_eq!(&data[..DOMAIN.len()], DOMAIN);
        let mut h = Sha256::new();
        h.update([self.key]);
        h.update(data);
        self.answers.then(|| h.finalize().into())
    }
    fn counter(&mut self) -> Option<u64> {
        self.answers.then_some(self.count)
    }
    fn next(&mut self) -> Option<u64> {
        self.count += self.answers as u64;
        self.counter()
    }
}

fn wired() -> Choices {
    let mut c = DEFAULTS;
    c.set(NETWORK, 1);
    c
}

fn refused(k: &Tpm, raw: &[u8]) -> Refused {
    match load(&mut k.clone(), Some(raw)) {
        Loaded::Refused(r) => r,
        other => panic!("taken: {other:?}"),
    }
}

#[test]
fn any_choices_come_back_as_saved() {
    let mut b = Bytes(5);
    for start in [GOOD, NONE] {
        let mut k = start;
        for _ in 0..500 {
            let c = Choices::new(core::array::from_fn(|i: usize| b.next() % LIMITS[i])).unwrap();
            let raw = save(&mut k, &c).unwrap();
            let sealed = k.present;
            assert_eq!(load(&mut k, Some(&raw)), Loaded::Kept { choices: c, sealed });
        }
    }
    assert_eq!(load(&mut GOOD.clone(), None), Loaded::None);
    assert_eq!(CHOICES, 16);
}

#[test]
fn one_changed_bit_anywhere_is_refused() {
    for k in [GOOD, NONE] {
        let mut k = k;
        let raw = save(&mut k, &wired()).unwrap();
        for at in 0..LEN {
            for bit in 0..8 {
                let mut bad = raw;
                bad[at] ^= 1 << bit;
                refused(&k, &bad);
            }
        }
    }
}

#[test]
fn cut_short_or_grown_is_refused() {
    let mut k = GOOD;
    let raw = save(&mut k, &wired()).unwrap();
    for n in 0..LEN {
        assert_eq!(refused(&k, &raw[..n]), Refused::Shape, "{n} bytes");
    }
    let mut long = raw.to_vec();
    long.push(0);
    assert_eq!(refused(&k, &long), Refused::Shape);
}

#[test]
fn an_older_save_put_back_is_refused() {
    let mut k = GOOD;
    let old = save(&mut k, &wired()).unwrap();
    let new = save(&mut k, &DEFAULTS).unwrap();
    assert_eq!(refused(&k, &old), Refused::Older);
    assert!(load(&mut k, Some(&new)).choices().is_some());
    k.count -= 2;
    assert_eq!(refused(&k, &new), Refused::Older, "a counter behind the record");
}

#[test]
fn a_record_of_another_machine_or_boot_policy_is_refused() {
    let raw = save(&mut GOOD.clone(), &wired()).unwrap();
    assert_eq!(refused(&Tpm { key: 2, count: 42, ..GOOD }, &raw), Refused::Changed);
}

#[test]
fn a_record_without_a_seal_does_not_stand_in_for_one() {
    let plain = save(&mut NONE.clone(), &wired()).unwrap();
    assert_eq!(refused(&GOOD, &plain), Refused::NotSealed);
    let mut k = GOOD;
    let sealed = save(&mut k, &wired()).unwrap();
    assert_eq!(refused(&NONE, &sealed), Refused::NoTpm);
    assert_eq!(refused(&Tpm { answers: false, ..k }, &sealed), Refused::NoTpm);
}

#[test]
fn a_tpm_that_does_not_answer_saves_nothing() {
    assert_eq!(save(&mut Tpm { answers: false, ..GOOD }, &wired()), None);
}

#[test]
fn a_version_from_the_future_is_named_as_one() {
    let mut k = NONE;
    let mut raw = save(&mut k, &wired()).unwrap();
    raw[4] = 2;
    assert_eq!(refused(&k, &raw), Refused::Version);
}

#[test]
fn a_whole_record_around_a_bad_value_is_refused() {
    let mut raw = save(&mut NONE.clone(), &wired()).unwrap();
    raw[20 + 8 + NETWORK] = 3;
    let mut m = DOMAIN.to_vec();
    m.extend_from_slice(&raw[..BODY]);
    raw[BODY..].copy_from_slice(blake3::hash(&m).as_bytes());
    assert_eq!(refused(&NONE, &raw), Refused::Value);
}

/// The body of the fuzz target, over bytes made here.
#[test]
fn any_bytes_are_refused_or_say_what_they_said() {
    let mut b = Bytes(99);
    let whole = save(&mut NONE.clone(), &wired()).unwrap();
    for _ in 0..100_000 {
        let mut raw = whole.to_vec();
        for _ in 0..b.next() % 6 {
            raw[b.next() as usize % LEN] = b.next();
        }
        raw.truncate(LEN - (b.next() as usize % 8) / 7 * (b.next() as usize % LEN));
        if let Loaded::Kept { sealed, .. } = load(&mut NONE.clone(), Some(&raw)) {
            assert!(!sealed && raw == whole);
        }
    }
}
