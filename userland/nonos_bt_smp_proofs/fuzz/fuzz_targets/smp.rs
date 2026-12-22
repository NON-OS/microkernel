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

//! Any bytes as a responder's side of LE Secure Connections pairing, each a
//! length octet and that many bytes. A PDU that reads frames back to the same
//! octets, and Pairing parameters that read write back the same six. An
//! initiator fed every PDU in turn never panics, sends only PDUs that read,
//! and once it has finished stays finished and sends nothing more.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_bt_smp::pairing::{Initiator, Random};
use nonos_bt_smp::pdu::{auth, frame, keys, parse, Pairing};

struct Draw(u64);

impl Random for Draw {
    fn fill(&mut self, out: &mut [u8]) {
        for b in out.iter_mut() {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            *b = self.0 as u8;
        }
    }
}

fn read_back(pdu: &[u8]) {
    let Ok((code, params)) = parse(pdu) else { return };
    assert_eq!(frame(code, params).as_deref(), Ok(pdu), "framed back whole");
    if let Ok(p) = Pairing::parse(params) {
        assert_eq!(&p.params()[..], params);
    }
}

fuzz_target!(|data: &[u8]| {
    let ours = Pairing::parse(&[0x03, 0, auth::BONDING | auth::SC, 16, 0, keys::ENC]);
    let ours = ours.expect("this host's own request reads");
    let mut rng = Draw(0x9e37_79b9_7f4a_7c15 ^ data.len() as u64);
    let Ok((mut me, first)) = Initiator::start(ours, [0; 7], [1; 7], &mut rng, 0) else { return };
    assert!(parse(&first).is_ok());
    let (mut rest, mut now) = (data, 0u64);
    while let Some((&n, tail)) = rest.split_first() {
        let (pdu, next) = tail.split_at(usize::from(n).min(tail.len()));
        rest = next;
        now += 1;
        read_back(pdu);
        let done = me.state().finished();
        let step = me.on_pdu(pdu, &mut rng, now);
        assert!(step.send.iter().all(|p| parse(p).is_ok()), "a PDU sent that does not read");
        if done {
            assert!(step.send.is_empty() && me.state().finished(), "a finished pairing went on");
        }
    }
});
