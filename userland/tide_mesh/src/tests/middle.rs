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

//! A machine in the middle. It answers the hello of the shower with a key
//! of its own and sends the typer a hello of its own, so it holds a secret
//! with each. It does not know the code. Its best play: commit to a guess,
//! let the shower open first, read the digit of that round out of the
//! opening, and prove that digit to the typer. The shower then finds the
//! guess wrong and ends; the middle has one digit and no way to the next.

use alloc::vec::Vec;

use nsh_crypto::{encapsulate, ClientKem, Secret};

use super::fixtures::{bytes, shower, typer, SHOWER, TYPER};
use crate::commit::{commit, nonce, SHOWS, TYPES};
use crate::keys::{keys, Keys};
use crate::wire::{message, read, COMMIT, HELLO, OPEN, REPLY};
use crate::{Shows, Types, DIGITS};

/// How far the middle got: the rounds it passed with each side, and
/// whether either side came to a pair with it.
struct Got {
    shower: usize,
    typer: usize,
    paired: bool,
    learned: Vec<u8>,
}

/// Both key exchanges, done by the middle: its keys with each side.
fn between(seed: u16, a: &mut Shows, hello: &[u8], b: &mut Types) -> (Keys, Keys, Vec<u8>) {
    let ek: [u8; nsh_crypto::EK_LEN] = read(hello, HELLO, 0).expect("a hello");
    let (ct, secret) = encapsulate(&ek, Secret::new(bytes(seed, 8))).expect("a key");
    let with_shower = keys(&secret, &ek, &ct).expect("keys");
    let (kem, mine) = ClientKem::new(Secret::new(bytes(seed, 9)));
    let reply = b.hear(&SHOWER, &message(HELLO, 0, &mine)).expect("hello").say.expect("reply");
    let their: [u8; nsh_crypto::CT_LEN] = read(&reply, REPLY, 0).expect("a reply");
    let with_typer = keys(&kem.decapsulate(&their), &mine, &their).expect("keys");
    let first = a.hear(&TYPER, &message(REPLY, 0, &ct)).expect("reply").say.expect("commit");
    (with_shower, with_typer, first)
}

fn play(seed: u16, guess: u8) -> Got {
    let (mut a, hello) = shower(seed);
    let mut b = typer(seed, &a.code().shown());
    let (ka, kb, mut given) = between(seed, &mut a, &hello, &mut b);
    let seed_of_nonces = Secret::new(bytes(seed, 10));
    let mut got = Got { shower: 0, typer: 0, paired: false, learned: Vec::new() };
    for round in 0..DIGITS as u8 {
        // To the shower: a commitment to a guess, made before it opens.
        let mine = nonce(&seed_of_nonces, round);
        let guessed = commit(&ka.commit, TYPES, round, guess, &mine);
        let Ok(step) = a.hear(&TYPER, &message(COMMIT, round, &guessed)) else { break };
        let opened: [u8; 32] = read(&step.say.expect("it opens"), OPEN, round).expect("open");
        let theirs: [u8; 32] = read(&given, COMMIT, round).expect("a commitment");
        let digit = (0..10).find(|d| commit(&ka.commit, SHOWS, round, *d, &opened) == theirs);
        let digit = digit.expect("the opening gives the digit away");
        got.learned.push(digit);
        // To the typer: that digit, proved under the keys held with it.
        let proof = commit(&kb.commit, SHOWS, round, digit, &mine);
        let Ok(_) = b.hear(&SHOWER, &message(COMMIT, round, &proof)) else { break };
        let Ok(step) = b.hear(&SHOWER, &message(OPEN, round, &mine)) else { break };
        (got.typer, got.paired) = (got.typer + 1, got.paired || step.pair.is_some());
        // Back to the shower, which now checks the guess.
        let Ok(step) = a.hear(&TYPER, &message(OPEN, round, &mine)) else { break };
        (got.shower, got.paired) = (got.shower + 1, got.paired || step.pair.is_some());
        let Some(next) = step.say else { break };
        given = next;
    }
    got
}

#[test]
fn a_machine_in_the_middle_gets_one_digit_and_no_pair() {
    let (mut most, mut lucky) = (0, 0);
    for seed in 100..160u16 {
        let got = play(seed, 3);
        assert!(!got.paired, "seed {seed}");
        let code = shower(seed).0.code().shown().replace('-', "");
        let learned: Vec<u8> = got.learned.iter().map(|d| b'0' + d).collect();
        assert_eq!(learned, code.as_bytes()[..learned.len()], "what it learned is the code");
        // The typer goes one round past the shower and no further.
        assert_eq!(got.typer, got.shower + 1, "seed {seed}");
        assert_eq!(got.shower, code.bytes().take_while(|d| *d == b'3').count(), "seed {seed}");
        most = most.max(got.typer);
        lucky += usize::from(got.shower > 0);
    }
    assert!(
        most < DIGITS && lucky > 0,
        "{lucky} of 60 guessed a first digit; at most {most} rounds"
    );
}

#[test]
fn the_typer_opens_nothing_to_a_machine_that_has_not_proved_the_digit() {
    let (mut a, hello) = shower(170);
    let mut b = typer(170, &a.code().shown());
    let (_, kb, _) = between(170, &mut a, &hello, &mut b);
    let wrong = (a.code().digit(0) + 1) % 10;
    let proof = commit(&kb.commit, SHOWS, 0, wrong, &[4; 32]);
    let step = b.hear(&SHOWER, &message(COMMIT, 0, &proof)).expect("a commitment is taken");
    assert!(step.say.is_some_and(|m| m[0] == COMMIT), "it commits, and opens nothing yet");
    let opened = b.hear(&SHOWER, &message(OPEN, 0, &[4; 32]));
    assert_eq!(opened.err(), Some(crate::MeshError::Code), "a wrong digit gets no opening");
}
