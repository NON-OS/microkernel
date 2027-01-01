// NONOS Operating System (AGPL-3.0-or-later)
//! An AIC of any revision whose registers say anything, in windows of any
//! size, under any lines opened, closed and finished and any events: no
//! panic; no access past the window it was given; no two lines share a mask
//! bit; only an open line is ever unmasked; and an event gives a line only
//! for an interrupt the AIC has.

#![no_main]

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use apple_proofs::apple::aic::{Aic, Regs, Taken};
use apple_proofs::apple::aic_layout::Revision;
use apple_proofs::apple::aic_open::OpenLines;
use libfuzzer_sys::fuzz_target;

#[derive(Default)]
struct Window {
    size: u64,
    regs: [u32; 3],
    event: Cell<u32>,
    wrote: RefCell<Vec<(u32, u32)>>,
}

impl Regs for &Window {
    fn read(&self, offset: u32) -> u32 {
        // The reports of the AIC lie in the first page, which is always mapped.
        assert!(offset < 0x1000 || u64::from(offset) + 4 <= self.size, "read at {offset:#x}");
        match offset {
            0x4 => self.regs[0],
            0xc => self.regs[1],
            0x14 => self.regs[2],
            _ => self.event.get(),
        }
    }

    fn write(&self, offset: u32, value: u32) {
        assert!(offset % 4 == 0 && u64::from(offset) + 4 <= self.size, "write at {offset:#x}");
        self.wrote.borrow_mut().push((offset, value));
    }
}

fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fuzz_target!(|data: &[u8]| {
    let Some((head, ops)) = data.split_at_checked(18) else { return };
    let revision = [Revision::V1, Revision::V2, Revision::V3][usize::from(head[0] % 3)];
    let (size, events_size) = (u64::from(word(&head[13..])) >> 8, u64::from(head[17]));
    let regs = [word(&head[1..]), word(&head[5..]), word(&head[9..])];
    let core = Window { size, regs, ..Window::default() };
    let other = Window { size: events_size, ..Window::default() };
    // AIC1 reads its events from the core window.
    let one = revision == Revision::V1;
    let (events, events_size) = if one { (&core, size) } else { (&other, events_size) };
    let Ok(aic) = Aic::probe(revision, &core, size, events, events_size) else { return };
    assert!(core.wrote.borrow().is_empty(), "written while only looked at");
    aic.reset();
    aic.reset_cpu();
    core.wrote.borrow_mut().clear();
    let (mut lines, mut open) = (OpenLines::new(), BTreeSet::new());
    let mut bits: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for op in ops.chunks_exact(5) {
        let (kind, v) = (op[0] % 4, word(&op[1..]));
        // Most numbers are near the lines there are.
        let line = if op[0] & 0x80 == 0 { v % 5200 } else { v };
        match kind {
            0 => {
                let did = lines.open(&aic, line);
                assert_eq!(did, aic.reaches(line));
                if did {
                    open.insert(line);
                    let wrote = core.wrote.borrow()[0];
                    assert_eq!(*bits.entry(wrote).or_insert(line), line, "one bit, two lines");
                }
            }
            1 => {
                assert_eq!(lines.close(&aic, line), aic.reaches(line));
                open.remove(&line);
            }
            2 => {
                lines.finish(&aic, line);
                assert_eq!(!core.wrote.borrow().is_empty(), open.contains(&line));
            }
            _ => {
                events.event.set(if op[0] & 0x80 == 0 { v & 0x0104_ffff } else { v });
                let (die, irq) = (events.event.get() >> 24, events.event.get() & 0xffff);
                match aic.take() {
                    Taken::Line(l) => {
                        assert!(irq < aic.counts().nr_irq && die < aic.counts().nr_die);
                        assert!(aic.reaches(l) && aic.line_of(die, irq) == Some(l));
                    }
                    Taken::Stranded { die, irq } => assert_eq!(aic.line_of(die, irq), None),
                    Taken::StrayIpi => assert_eq!(!core.wrote.borrow().is_empty(), one),
                    Taken::Nothing => assert_eq!(events.event.get(), 0),
                    Taken::Unknown(raw) => assert_eq!(raw, events.event.get()),
                }
            }
        }
        assert!(core.wrote.borrow().len() <= 1);
        assert_eq!(lines.is_open(line), open.contains(&line));
        core.wrote.borrow_mut().clear();
    }
});
