// NONOS Operating System (AGPL-3.0-or-later)
//! A SART of any layout, with any registers at its start, some that may not
//! take a write, under any sequence of ranges allowed and removed: no panic;
//! an entry the firmware set never changes; the entries of this kernel never
//! overlap; a range allowed reads back whole; and one removed is gone.

#![no_main]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use apple_proofs::apple::aic::Regs;
use apple_proofs::apple::sart::{Sart, SartError};
use libfuzzer_sys::fuzz_target;

struct Model {
    regs: RefCell<[u32; 48]>,
    stuck: Cell<usize>,
}

impl Regs for &Model {
    fn read(&self, offset: u32) -> u32 {
        self.regs.borrow()[offset as usize / 4]
    }
    fn write(&self, offset: u32, value: u32) {
        if self.stuck.get() != offset as usize / 4 {
            self.regs.borrow_mut()[offset as usize / 4] = value;
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, ops)) = data.split_at_checked(17) else { return };
    let v = usize::from(head[0] % 3);
    let name = [&b"apple,t8015-sart"[..], b"apple,t8103-sart", b"apple,t6000-sart"][v];
    let m = Model { regs: RefCell::new([0; 48]), stuck: Cell::new(99) };
    let words = if v == 2 { 48 } else { 32 };
    for c in head[1..].chunks_exact(4).filter(|c| c[0] & 0x80 != 0) {
        let at = usize::from(c[0] & 63) % words;
        m.regs.borrow_mut()[at] = u32::from_le_bytes([c[1], c[2], c[3], c[1]]);
    }
    let first = *m.regs.borrow();
    let theirs: Vec<usize> =
        (0..words).filter(|w| (0..3).any(|r| first[r * 16 + w % 16] != 0)).collect();
    let mut s = Sart::probe(&m, name).unwrap();
    let mut ours: BTreeSet<(u64, u64)> = BTreeSet::new();
    let mut hurt = false;
    for op in ops.chunks_exact(6) {
        let pa = u64::from(u16::from_le_bytes([op[1], op[2]])) << (op[3] % 34);
        let len = u64::from(op[4]) << (op[3] / 34 + 9);
        m.stuck.set(if op[0] & 0x80 == 0 { 99 } else { usize::from(op[5]) % words });
        if op[0] & 1 == 0 {
            match s.allow(pa, len) {
                Ok(()) => {
                    assert!(len > 0 && pa % 4096 == 0 && len % 4096 == 0);
                    assert!(ours.iter().all(|&(a, n)| pa + len <= a || a + n <= pa));
                    ours.insert((pa, len));
                }
                Err(SartError::Stuck(_)) => hurt = true,
                Err(SartError::Changed(_)) => assert!(hurt),
                Err(_) => {}
            }
        } else {
            let had = ours.contains(&(pa, len));
            match s.remove(pa, len) {
                Ok(()) => assert!(ours.remove(&(pa, len))),
                Err(SartError::NotOurs) => assert!(!had),
                Err(SartError::Stuck(_)) => hurt = true,
                Err(SartError::Changed(_)) => assert!(hurt),
                Err(_) => assert!(!had),
            }
        }
        for &w in &theirs {
            assert_eq!(m.regs.borrow()[w], first[w], "register {w} of the firmware");
        }
        if !hurt {
            assert_eq!(s.held(), ours.len());
        }
    }
});
