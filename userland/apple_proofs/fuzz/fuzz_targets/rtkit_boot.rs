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

//! The boot handshake of RTKit fed any sequence of management messages: it never
//! panics; it answers HELLO at most once, with a version inside the range
//! offered; it starts endpoints and sends AP power ON only after the last
//! page of the endpoint map, each at most once; it starts only endpoints
//! the map announced; and it calls the coprocessor running only after AP
//! power ON was sent and both power states read ON.

#![no_main]

use apple_proofs::apple::rtkit::{ap_power, ep, mgmt, power, Mgmt};
use apple_proofs::apple::rtkit_boot::{Boot, Phase};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let (mut b, _) = Boot::wake();
    let (mut acked, mut last_seen, mut ap_sent) = (false, false, false);
    for w in data.chunks_exact(8) {
        let m = mgmt(u64::from_le_bytes(w.try_into().unwrap()));
        let before = b.phase();
        let Ok(out) = b.step(m) else { continue };
        if let Mgmt::EpMap { last: true, .. } = m {
            last_seen |= before == Phase::EpMap;
        }
        for s in out.iter() {
            assert_eq!(s.endpoint, ep::MGMT);
            match (s.payload >> 52) & 0xff {
                2 => {
                    assert!(!acked, "HELLO answered twice");
                    acked = true;
                    let Mgmt::Hello { min, max } = m else { panic!("an ack with no HELLO") };
                    let v = (s.payload & 0xffff) as u16;
                    assert!(min <= v && v <= max);
                }
                5 => {
                    assert!(last_seen, "an endpoint started before the map ended");
                    assert!(b.endpoints.has(((s.payload >> 32) & 0xff) as u8));
                }
                0xb => {
                    assert!(last_seen && !ap_sent, "AP power before the map, or twice");
                    assert_eq!(s, ap_power(power::ON));
                    ap_sent = true;
                }
                8 => assert!(matches!(m, Mgmt::EpMap { .. })),
                t => panic!("sent a management message of type {t}"),
            }
        }
        if b.running() {
            assert!(ap_sent && b.iop & 0xff == power::ON && b.ap & 0xff == power::ON);
        }
    }
});
