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

//! Any answer firmware gives to _OSC or to function 0 of a _DSM, of any
//! shape and length: the readers never panic, call firmware no more than
//! twice for an _OSC, send the query flag first and a status of zero with
//! the commit, keep exactly as many words as were sent, and never keep a
//! capability bit that was not asked for, not claimed or not offered; a
//! status naming a failure is refused. A _DSM mask offers nothing without
//! bit 0, reads no byte past the eighth, and offers no function past 63.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::exec::{Fault, FaultKind};
use nonos_aml::load::Aml;
use nonos_aml::object::Object;
use nonos_aml::platform::{
    negotiate, offer_then_claim, offered_mask, offers, PCI_HOST_UUID, QUERY,
};

/// Bytes taken from the front of the input, zeros once it runs out.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take(&mut self, n: usize) -> Vec<u8> {
        let k = n.min(self.0.len());
        let (head, rest) = self.0.split_at(k);
        self.0 = rest;
        let mut v = head.to_vec();
        v.resize(n, 0);
        v
    }
    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn word(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
}

/// One answer: a buffer of up to 4 KiB, an integer, a string, a package of
/// buffers, or a fault.
fn answer(b: &mut Bytes) -> Result<Object, Fault> {
    match b.byte() % 5 {
        0 => {
            let n = usize::from(u16::from_le_bytes([b.byte(), b.byte()])) % 4097;
            Ok(Object::buffer(b.take(n)))
        }
        1 => Ok(Object::Integer(u64::from(b.word()) << 32 | u64::from(b.word()))),
        2 => {
            let n = usize::from(b.byte() % 16);
            Ok(Object::string(&b.take(n)))
        }
        3 => {
            let n = usize::from(b.byte() % 4);
            Ok(Object::package(vec![Object::buffer(b.take(8)); n]))
        }
        _ => Err(Fault::new(FaultKind::Region, 0, 0)),
    }
}

fn words(o: &Object) -> Vec<u32> {
    let Object::Buffer(b) = o else { panic!("an _OSC argument that is no buffer") };
    let b = b.borrow();
    b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}

const FAILED: u32 = 0b1110;

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let n = 1 + usize::from(b.byte() % 5);
    let asked: Vec<u32> = (0..n).map(|_| b.word()).collect();
    let claim: Vec<u32> = (0..n).map(|_| b.word()).collect();
    let answers = [answer(&mut b), answer(&mut b)];
    let mut sent = Vec::new();
    let mut fw = |_: &mut Aml, _, args: Vec<Object>| {
        sent.push(words(&args[3]));
        answers.get(sent.len() - 1).cloned().unwrap_or(Err(Fault::new(FaultKind::Region, 0, 0)))
    };
    let got =
        offer_then_claim(&mut Aml::default(), &mut fw, 0, (&PCI_HOST_UUID, 1), &asked, &claim);
    assert!(sent.len() <= 2, "{} calls", sent.len());
    assert_eq!(sent[0][0], QUERY, "the query flag first");
    assert!(sent.iter().all(|s| s.len() == n), "as many words as asked");
    if let Ok((offered, granted)) = &got {
        assert_eq!((offered.len(), granted.len(), sent.len()), (n, n, 2));
        assert_eq!(sent[1][0], 0, "the commit carries no query flag");
        assert_eq!(granted[0] & FAILED, 0, "a failed status is refused");
        for i in 1..n {
            assert_eq!(offered[i] & !asked[i], 0, "word {i}: offered past the ask");
            assert_eq!(granted[i] & !(asked[i] & claim[i] & offered[i]), 0, "word {i}: granted");
        }
    }
    let mut calls = 0;
    let mut fw = |_: &mut Aml, _, _: Vec<Object>| {
        calls += 1;
        answers.get(calls - 1).cloned().unwrap_or(Err(Fault::new(FaultKind::Region, 0, 0)))
    };
    if let Ok(g) = negotiate(&mut Aml::default(), &mut fw, 0, (&PCI_HOST_UUID, 1), &asked) {
        assert_eq!(g.len(), n);
        assert!((1..n).all(|i| g[i] & !asked[i] == 0), "negotiate keeps no bit not asked");
    }
    assert!(calls <= 2, "{calls} calls");
    for a in answers.iter().flatten() {
        let m = offered_mask(Some(a));
        assert!(m == 0 || m & 1 != 0, "a mask without bit 0 offers nothing: {m:#x}");
        if let Object::Buffer(buf) = a {
            let head = buf.borrow().iter().take(8).copied().collect();
            assert_eq!(m, offered_mask(Some(&Object::buffer(head))), "no byte past the eighth");
        }
        for f in 0..80u64 {
            assert!(!offers(m, f) || (f < 64 && m & 1 != 0 && m >> f & 1 != 0), "function {f}");
        }
    }
});
