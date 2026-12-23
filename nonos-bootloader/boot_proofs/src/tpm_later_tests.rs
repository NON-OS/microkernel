// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A TPM that says later is asked again, a bounded number of times, and any
//! other answer stands (tpm_nv/submit.rs).

use crate::security::tpm_nv::submit::{persist, runs_later, wait_more, BOOT_WAIT_MS, PAUSES_MS};

const LATER: [u32; 5] = [0x908, 0x90A, 0x920, 0x922, 0x923];

fn answer(resp: &mut [u8], rc: u32) -> usize {
    resp[..10].copy_from_slice(&[0x80, 0x01, 0, 0, 0, 10, 0, 0, 0, 0]);
    resp[6..10].copy_from_slice(&rc.to_be_bytes());
    10
}

/// Runs a command against `script`, whose last code repeats: the code the
/// caller reads, how often it was sent and the pauses.
fn run(script: &[u32]) -> (u32, usize, Vec<u32>) {
    let (mut sent, mut pauses, mut resp) = (0usize, Vec::new(), [0xAAu8; 32]);
    let once = |cmd: &[u8], resp: &mut [u8]| {
        assert_eq!(cmd, b"command");
        let rc = script[sent.min(script.len() - 1)];
        sent += 1;
        Ok::<_, ()>(answer(resp, rc))
    };
    let n = persist(b"command", &mut resp, once, |ms| {
        pauses.push(ms);
        true
    })
    .unwrap();
    assert_eq!(n, 10);
    (u32::from_be_bytes(resp[6..10].try_into().unwrap()), sent, pauses)
}

#[test]
fn each_later_answer_is_asked_again_until_it_runs() {
    for rc in LATER {
        assert_eq!(run(&[rc, rc, 0]), (0, 3, PAUSES_MS[..2].to_vec()), "{rc:x}");
    }
}

#[test]
fn any_other_answer_stands_at_once() {
    // LOCKOUT, CANCELED, a missing index, an authorisation failure, success.
    for rc in [0x921, 0x909, 0x18B, 0x98E, 0] {
        assert_eq!(run(&[rc, 0]), (rc, 1, vec![]), "{rc:x}");
        assert!(!runs_later(rc));
    }
}

#[test]
fn a_tpm_that_never_gets_ready_is_given_up() {
    let (rc, sent, pauses) = run(&[0x922]);
    assert_eq!((rc, sent), (0x922, PAUSES_MS.len() + 1));
    assert!(pauses.iter().sum::<u32>() <= 3000);
    assert!(pauses.windows(2).all(|w| w[1] > w[0]));
}

#[test]
fn a_command_that_is_not_sent_is_not_sent_again() {
    let mut sent = 0;
    let once = |_: &[u8], _: &mut [u8]| {
        sent += 1;
        Err::<usize, _>("no TCG2 protocol")
    };
    assert_eq!(persist(b"c", &mut [0; 32], once, |_| true), Err("no TCG2 protocol"));
    assert_eq!(sent, 1);
}

#[test]
fn an_answer_shorter_than_a_header_is_no_later() {
    let (mut resp, mut sent) = ([0u8; 32], 0);
    answer(&mut resp, 0x922);
    let once = |_: &[u8], _: &mut [u8]| {
        sent += 1;
        Ok::<_, ()>(9)
    };
    assert_eq!(persist(b"c", &mut resp, once, |_| true), Ok(9));
    assert_eq!(sent, 1);
}

#[test]
fn the_last_answer_does_not_show_through_the_next() {
    let (mut first, mut resp) = (true, [0xAAu8; 32]);
    let once = |_: &[u8], resp: &mut [u8]| {
        let n = if first { answer(resp, 0x922) } else { 0 };
        first = false;
        Ok::<_, ()>(n)
    };
    assert_eq!(persist(b"c", &mut resp, once, |_| true), Ok(0));
    assert_eq!(resp, [0; 32]);
}

/// Every command of a boot against a TPM that is never ready: the waits add up
/// to the bound of the boot, and each command after it is sent once.
#[test]
fn one_boot_waits_for_its_tpm_no_longer_than_the_bound() {
    let (mut waited, mut sent) = (0, Vec::new());
    for _ in 0..200 {
        let mut n = 0;
        let once = |_: &[u8], resp: &mut [u8]| {
            n += 1;
            Ok::<_, ()>(answer(resp, 0x922))
        };
        let pause = |ms| wait_more(waited, ms).map(|total| waited = total).is_some();
        assert_eq!(persist(b"c", &mut [0; 32], once, pause), Ok(10));
        sent.push(n);
    }
    assert!(waited <= BOOT_WAIT_MS && waited > BOOT_WAIT_MS - 1280, "{waited}");
    assert_eq!(sent.last(), Some(&1));
}
