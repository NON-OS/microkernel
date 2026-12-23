// NONOS Operating System (AGPL-3.0-or-later)
//! Two DARTs behind the IOMMU contract of the kernel under any sequence of
//! domain allocations, frees, attaches, detaches, maps and unmaps, with
//! TLBs that may stick: it never panics, never reads or frees a table it
//! freed, never frees one twice; a stream translates only through the root
//! of a live domain, and through none of a domain a flush stuck under; and the tables of each domain map exactly what its maps
//! and unmaps say, a refused map changing nothing.

#![no_main]

use std::collections::{HashMap, HashSet};

use apple_proofs::dart::geometry::PAGE;
use apple_proofs::dart::pte::Access;
use apple_proofs::dart::regs::*;
use apple_proofs::dart::set::{DartSet, SetError, Unit, MAX_DOMAINS};
use libfuzzer_sys::fuzz_target;

#[path = "dart_set_regs.rs"]
mod regs;
use regs::{Model, Regs};

const RW: Access = Access { read: true, write: true, cached: true };

fuzz_target!(|data: &[u8]| {
    let regs = [Regs::default(), Regs::default()];
    let units = regs.iter().enumerate().map(|(i, r)| Unit::probe(0x100 + i as u32, r).unwrap());
    let mut s = DartSet::new(units.collect());
    let mut m = Model(HashMap::new(), 48);
    let mut live = [false; MAX_DOMAINS];
    // What each domain has mapped, while it is known: None once a flush
    // stuck partway through an unmap or a map was stranded.
    let mut stuck = [false; MAX_DOMAINS];
    let mut mapped: Vec<Option<HashSet<u64>>> = vec![Some(HashSet::new()); MAX_DOMAINS];
    for op in data.chunks_exact(3) {
        let d = usize::from(op[1] % 4);
        let (unit, sid) = (0x100 + u32::from(op[2] >> 7), op[2] & 0xf);
        let iova = u64::from(op[2] & 7) * PAGE;
        let len = u64::from(op[1] >> 2 & 3) * PAGE;
        let range: Vec<u64> = (0..len / PAGE).map(|i| iova + i * PAGE).collect();
        regs[usize::from(op[0] >> 7)].stuck.set(op[0] & 0x40 != 0);
        match op[0] % 6 {
            0 => {
                if let Ok(at) = s.allocate() {
                    (live[at], stuck[at], mapped[at]) = (true, false, Some(HashSet::new()));
                }
            }
            1 => {
                if s.free(d, &mut m).is_ok() {
                    live[d] = false;
                }
            }
            2 => drop(s.attach(d, unit, sid, &mut m)),
            3 => drop(s.detach(d, unit, sid)),
            4 => match s.map(d, (iova, 0x9_0000_0000, len), RW, &mut m) {
                Ok(()) => mapped[d].iter_mut().for_each(|k| k.extend(range.iter().copied())),
                Err(SetError::Stranded) => (stuck[d], mapped[d]) = (true, None),
                Err(_) => {}
            },
            _ => match s.unmap(d, iova, len, &mut m) {
                Ok(()) | Err(SetError::NotMapped) => {
                    mapped[d].iter_mut().for_each(|k| k.retain(|a| !range.contains(a)))
                }
                Err(SetError::Dart(_)) => (stuck[d], mapped[d]) = (true, None),
                Err(_) => {}
            },
        }
        for at in (0..MAX_DOMAINS).filter(|&at| live[at]) {
            let (Some(space), Some(k)) = (s.space(at), &mapped[at]) else { continue };
            for a in 0..8 {
                let got = space.translate(&mut m, a * PAGE).is_some();
                assert_eq!(got, k.contains(&(a * PAGE)), "domain {at} page {a}");
            }
        }
        let roots: Vec<u32> = (0..MAX_DOMAINS)
            .filter(|&at| live[at] && !stuck[at])
            .filter_map(|at| s.space(at))
            .map(|sp| TTBR_VALID | (((sp.root >> TTBR_SHIFT) as u32) << TTBR_ADDR_FIELD_SHIFT))
            .collect();
        for r in &regs {
            for sid in 0..8u8 {
                let on = r.r.borrow().get(&tcr(sid)).is_some_and(|v| v & TCR_TRANSLATE_ENABLE != 0);
                let ttbr = r.r.borrow().get(&ttbr(sid)).copied().unwrap_or(0);
                assert!(!on || roots.contains(&ttbr), "stream {sid} on through no live root");
            }
        }
    }
});
