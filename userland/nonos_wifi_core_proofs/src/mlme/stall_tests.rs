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

//! A hostile access point that keeps a WPA2 handshake talking and never
//! lets it finish: once associated it sends, every 10 ms, a fresh message 1
//! with a new ANonce and counter, a message 1 resent as it was, or octets
//! that are no handshake frame at all, and never a message 3. None of it
//! buys more time: the join ends at the handshake's own deadline, named a
//! timeout of the four-way step, and not a millisecond later. Each message
//! 1 is answered with one message 2 (a resent one too, as an access point
//! resends it when it lost the answer), what is no handshake frame is
//! answered with nothing, and once the join has ended nothing is sent at
//! all: what the station sends grows only with what the access point
//! sends, and stops with the join.

use super::frames::{assoc_resp, open_auth_ok};
use super::sim::{beacon, join, rsne, AP, STA};
use crate::ap_sim::message1;
use nonos_wifi_core::mlme::{MlmeFailure, MlmeState, FOURWAY_MS};
use nonos_wifi_core::rsn::JoinPolicy;
use nonos_wifi_core::wpa::akm::Akm;

const T0: u64 = 50_000;
const EVERY_MS: u64 = 10;

/// A small fixed generator, so each run feeds the same octets.
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn junk(seed: &mut u64) -> Vec<u8> {
    let len = (next(seed) % 140) as usize;
    (0..len).map(|_| next(seed) as u8).collect()
}

#[test]
fn a_handshake_kept_talking_and_never_finished_ends_at_its_own_deadline() {
    let mut m = join(JoinPolicy::ANY);
    m.on_mgmt(&beacon(AP, &[&rsne(&[2], 0, 4)]));
    m.on_mgmt(&open_auth_ok(AP, STA));
    m.on_mgmt(&assoc_resp(0));
    assert_eq!(m.state(), MlmeState::FourWay, "associated, the handshake begun");
    let start = T0;
    assert_eq!(m.deadline(start), Some(start + FOURWAY_MS));
    let (mut seed, mut m1s, mut answered, mut counter) = (0x5741_11ed_u64, 0u32, 0u32, 1u8);
    let mut anonce = [0x11u8; 32];
    let mut last_m1 = message1(Akm::Psk, counter, &anonce);
    let mut t = start;
    while t < start + FOURWAY_MS {
        let (frame, is_m1) = match next(&mut seed) % 3 {
            0 => {
                counter = counter.wrapping_add(1);
                anonce[(counter % 32) as usize] ^= 0x5a;
                last_m1 = message1(Akm::Psk, counter, &anonce);
                (last_m1.clone(), true)
            }
            1 => (last_m1.clone(), true),
            _ => (junk(&mut seed), false),
        };
        let sent = m.on_eapol(&frame).tx.is_some();
        assert!(is_m1 || !sent, "{t}: octets that are no message 1 answered");
        (m1s, answered) = (m1s + u32::from(is_m1), answered + u32::from(sent));
        assert!(!m.expire(t), "{t}: inside the handshake's time");
        assert_eq!(m.state(), MlmeState::FourWay, "{t}: never past message 2");
        assert_eq!(m.deadline(t), Some(start + FOURWAY_MS), "{t}: no frame moves the deadline");
        t += EVERY_MS;
    }
    assert!(m.expire(start + FOURWAY_MS), "ended at its deadline");
    let failure = (m.state(), m.failure(), m.expired());
    let timeout = Some(MlmeFailure::Timeout(MlmeState::FourWay));
    assert_eq!(failure, (MlmeState::Failed, timeout, true), "a timeout of the handshake");
    assert!(answered <= m1s, "{answered} answers to {m1s} message 1s");
    for k in 0..50 {
        let after = m.on_eapol(&message1(Akm::Psk, counter.wrapping_add(k), &anonce));
        assert!(after.tx.is_none(), "nothing sent once the join has ended");
    }
}
