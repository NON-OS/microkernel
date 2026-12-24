// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor memory under any sequence of requests at any address and
//! size, maps that may be refused or stranded, and stops whose unmaps may
//! fail: it never panics; every run given is 16 KiB aligned, nonzero,
//! inside the window and clear of every other; an asked address is used
//! only when it could be; memory goes back only after its unmap, once; and
//! a stranded run is kept, its address never given again.

#![no_main]

use std::collections::BTreeMap;

use apple_proofs::apple::coproc_memory::*;
use apple_proofs::apple::rtkit_session::Buffers;
use libfuzzer_sys::fuzz_target;

#[derive(Default)]
struct Space {
    maps: BTreeMap<u64, (u64, u64)>,
    next: Option<Mapped>,
    stuck: bool,
}

impl DmaSpace for Space {
    fn map(&mut self, iova: u64, pa: u64, len: u64) -> Mapped {
        let r = self.next.take().unwrap_or(Mapped::Yes);
        if r != Mapped::No {
            assert!(self.maps.iter().all(|(&a, &(_, l))| iova + len <= a || a + l <= iova));
            self.maps.insert(iova, (pa, len));
        }
        r
    }
    fn unmap(&mut self, iova: u64, len: u64) -> bool {
        if self.stuck {
            return false;
        }
        assert_eq!(self.maps.remove(&iova).map(|m| m.1), Some(len));
        true
    }
}

#[derive(Default)]
struct Frames {
    next: u64,
    out: BTreeMap<u64, u64>,
    written: BTreeMap<u64, Vec<u8>>,
}

impl DmaFrames for Frames {
    fn take(&mut self, len: u64) -> Option<u64> {
        let pa = 0x8_0000_0000 + self.next;
        self.next += len;
        self.out.insert(pa, len);
        Some(pa)
    }
    fn write(&mut self, pa: u64, bytes: &[u8]) {
        assert!(self.out.get(&pa).is_some_and(|&l| bytes.len() as u64 <= l), "past the run");
        self.written.insert(pa, bytes.to_vec());
    }
    fn give_back(&mut self, pa: u64, len: u64) {
        assert_eq!(self.out.remove(&pa), Some(len), "memory given back twice");
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, ops)) = data.split_at_checked(8) else { return };
    let w = u64::from_le_bytes(head.try_into().unwrap());
    let window = ((w & 0xffff) << 12, ((w >> 16) & 0xff_ffff) << 12);
    let Some(mut m) = CoprocMemory::new(Space::default(), Frames::default(), window) else {
        return;
    };
    for op in ops.chunks_exact(9) {
        let v = u64::from_le_bytes(op[1..9].try_into().unwrap());
        match op[0] % 5 {
            0 => {
                m.space.stuck = op[0] & 0x80 != 0;
                let before = m.runs().count();
                let kept = m.stop();
                assert_eq!(kept, if m.space.stuck { before } else { 0 });
            }
            k => {
                m.space.next = [None, Some(Mapped::No), Some(Mapped::Stranded)]
                    .get(usize::from(op[0] >> 6))
                    .copied()
                    .flatten();
                let bytes = v & 0xf_ffff;
                let at = (k & 1 == 0).then_some(v >> 20 << 12);
                let stranded = m.stranded;
                let free_before: Vec<Run> = m.runs().collect();
                // The third kind lends a file of a few pages at most.
                let (bytes, at, lent) = match k {
                    3 => (bytes & 0x7fff, None, true),
                    _ => (bytes, at, false),
                };
                let file = vec![op[1]; bytes as usize];
                let given = if lent { m.lend(&file) } else { m.give(1, bytes, at) };
                match given {
                    Some(iova) => {
                        let ok = |a: u64| {
                            a % RUN == 0
                                && a >= window.0.max(RUN)
                                && a + bytes.next_multiple_of(RUN) <= (window.1 & !(RUN - 1))
                                && free_before.iter().all(|r| {
                                    a + bytes.next_multiple_of(RUN) <= r.iova || r.iova + r.len <= a
                                })
                        };
                        assert!(ok(iova), "run at {iova:#x}");
                        if lent {
                            let pa = m.space.maps[&iova].0;
                            assert_eq!(m.frames.written[&pa], file, "not the file");
                        }
                        if let Some(a) = at.filter(|&a| ok(a)) {
                            assert_eq!(iova, a, "a usable asked address not used");
                        }
                    }
                    None if m.stranded > stranded => {
                        assert_eq!(
                            m.runs().count(),
                            free_before.len() + 1,
                            "a stranded run is kept"
                        );
                    }
                    None => {}
                }
            }
        }
        for (_, &(pa, _)) in &m.space.maps {
            assert!(m.frames.out.contains_key(&pa), "memory freed while still mapped");
        }
        let runs: Vec<Run> = m.runs().collect();
        for (i, r) in runs.iter().enumerate() {
            assert!(
                r.iova != 0
                    && runs[..i]
                        .iter()
                        .all(|o| r.iova + r.len <= o.iova || o.iova + o.len <= r.iova)
            );
        }
    }
});
