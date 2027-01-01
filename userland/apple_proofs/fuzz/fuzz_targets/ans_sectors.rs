// NONOS Operating System (AGPL-3.0-or-later)
//! The SSD read in sectors, stopped and started again, over the model machine
//! of the tests with a device that lies (ans_liar.rs). No panic and no call
//! without an end; what a read gives is what is on the disk, or zeros where
//! the device never wrote, never the bytes of another read; a run past the
//! end sends nothing; and a drive is started again only with nothing held.

#![no_main]

use std::cell::Cell;
use std::sync::OnceLock;

use apple_proofs::apple;
use apple_proofs::apple::ans_regs::AnsModel;
use apple_proofs::apple::ans_sectors::Sectors;
use apple_proofs::apple::ans_sectors_types::ReadError;
use apple_proofs::apple::ans_start::Ans;
use apple_proofs::apple::sart::Sart;
use apple_proofs::apple::sart_memory::SartMemory;
use libfuzzer_sys::fuzz_target;

#[path = "../ans_liar.rs"]
mod ans_liar;
#[path = "../../src/ans_model.rs"]
mod ans_model;
#[path = "../../src/ans_model_iop.rs"]
mod ans_model_iop;
#[path = "../../src/ans_model_port.rs"]
mod ans_model_port;
#[path = "../../src/ans_model_run.rs"]
mod ans_model_run;

use ans_liar::Liar;
use ans_model::{Break, Machine, BLOCKS};

/// The sectors whose bytes are known, each of them full of its own mark.
const KNOWN: u64 = 32 * 8;

fn mark(sector: u64) -> u8 {
    sector as u8 | 1
}

fuzz_target!(|data: &[u8]| {
    static IMAGE: OnceLock<Vec<u8>> = OnceLock::new();
    let image = IMAGE.get_or_init(|| (0..KNOWN).flat_map(|n| [mark(n); 512]).collect());
    let Some((ops, lies)) = data.split_at_checked(24) else { return };
    let (m, lies) = (Machine::default(), Cell::new(lies));
    let (lost, spoiled) = (Cell::new(false), Cell::new(false));
    image.clone_into(&mut m.image.borrow_mut());
    let dev = Liar::new(&m, &lies, &lost, &spoiled);
    let sart = Sart::probe(dev, b"apple,t6000-sart").unwrap();
    let memory = SartMemory::new(sart, m.frames());
    let chip = AnsModel::select(b"apple,t8132-nvme-ans2").unwrap();
    let mut d = Sectors::new(Ans::new(dev, dev, chip, memory, 0).unwrap());
    let now = Cell::new(0);
    let clock = || {
        now.set(now.get() + 9);
        if now.get() % 4 == 0 {
            m.finish_one();
        }
        now.get()
    };
    let broken = [Break::Silent(6), Break::Status(6), Break::WrongTag(6), Break::NoBlocks];
    m.broken.set(broken.get(usize::from(ops[23] >> 2)).copied());
    let _ = d.start(clock);
    for op in ops.chunks_exact(4) {
        m.hold.set(op[3] & 1 != 0);
        match op[0] % 8 {
            0 => drop(d.idle(clock)),
            1 => {
                let clean = d.stop(clock);
                let held = d.controller().memory().frames().out.len();
                assert_eq!(clean, held == 0, "{held} held");
                let _ = d.start_again(clock);
                assert!(clean || d.sectors().is_none(), "started over what it kept");
            }
            2 if op[3] > 0xf0 => m.crash(),
            2 => m.bad.set(Some((u64::from(op[1] % 32), 0x4281))),
            3 => m
                .broken
                .set([None, Some(Break::NeverOff), Some(Break::NoSleep)][op[1] as usize % 3]),
            _ => {
                let sector = u64::from(op[1]) + if op[3] > 0xfa { BLOCKS * 8 - 128 } else { 0 };
                let mut to = vec![0xee; (usize::from(op[2] % 40)) * 512];
                let end = sector + to.len() as u64 / 512;
                let size = d.sectors();
                spoiled.set(false);
                match d.read(sector, &mut to, clock) {
                    Ok(()) => {
                        assert!(size.is_some_and(|s| end <= s) && end > sector);
                        for (s, got) in (sector..KNOWN).zip(to.chunks(512)) {
                            let right = got.iter().all(|&b| b == mark(s) || b == 0);
                            assert!(spoiled.get() || right, "sector {s}");
                        }
                    }
                    Err(ReadError::Length) => assert!(to.is_empty()),
                    Err(ReadError::Beyond) => assert!(size.is_some_and(|s| end > s)),
                    Err(ReadError::Media(status)) => assert_ne!(status, 0),
                    Err(ReadError::Down(_) | ReadError::Stalled) => assert!(d.sectors().is_none()),
                }
            }
        }
    }
});
