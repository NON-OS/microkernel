// NONOS Operating System (AGPL-3.0-or-later)
//! The whole ANS, from its reset to live, reads and a stop, over the model
//! machine of the tests with a device that lies: completions of any content,
//! a controller that reads as gone or failed, a TCB that stays, SART
//! registers that read as anything, any mailbox words, a machine broken in
//! one way of the tests and a coprocessor that may crash. The model panics
//! on a command that is not a read of namespace 1 or a step of the start, and
//! on memory given back while the SART still allows it. Beyond that: no
//! panic, every start comes down, and the SART keeps no entry of this kernel
//! that it does not also hold the memory of.

#![no_main]

use std::cell::Cell;

use apple_proofs::apple;
use apple_proofs::apple::ans_command::Buffer;
use apple_proofs::apple::ans_regs::AnsModel;
use apple_proofs::apple::ans_start::{Ans, Phase};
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
use ans_model::Break::*;
use ans_model::Machine;

fuzz_target!(|data: &[u8]| {
    let Some((head, lies)) = data.split_at_checked(4) else { return };
    let (m, lies) = (Machine::default(), Cell::new(lies));
    let (lost, spoiled) = (Cell::new(false), Cell::new(false));
    let dev = Liar::new(&m, &lies, &lost, &spoiled);
    let chip = [&b"apple,t8103-nvme-ans2"[..], b"apple,t8132-nvme-ans2"][usize::from(head[0] & 1)];
    let at = [6, 5, 1][usize::from(head[3] % 3)];
    let broken = [
        NoHello,
        OwnAddress,
        NoSleep,
        CrashQuiet,
        NoBootStatus,
        Enabled,
        NeverReady,
        Fatal,
        NeverOff,
        NoBlocks,
        Silent(at),
        Status(at),
        WrongTag(at),
        Sticky(at),
    ];
    m.broken.set(broken.get(usize::from(head[3] / 3)).copied());
    let sart = Sart::probe(dev, b"apple,t6000-sart").unwrap();
    let memory = SartMemory::new(sart, m.frames());
    let mut a = Ans::new(dev, dev, AnsModel::select(chip).unwrap(), memory, 0).unwrap();
    let (mut now, mut next, mut sent, mut back) = (0, 0x9000_0000, 0, 0);
    for turn in 0..60_000 {
        now += 8 + u64::from(head[1] & 0x7f);
        match a.advance(now) {
            Phase::Live => {
                m.hold.set(head[2] & 1 != 0);
                next += 0x2000;
                // SAFETY: the address is a number to the model machine.
                let b = unsafe { Buffer::new(next, 4096) }.unwrap();
                if let Some(Ok(c)) = a.namespace().map(|n| n.read(7, b)) {
                    sent += u32::from(a.submit(c, now + u64::from(head[2])).is_ok());
                }
                if head[2] == 0xff && turn % 64 == 63 {
                    m.crash();
                }
                if turn % 3 == 0 {
                    m.finish_one();
                }
                back += u32::from(matches!(a.poll(now), Ok(Some(d)) if d.buffer.is_some()));
                if lies.get().is_empty() {
                    a.stop(now);
                }
            }
            Phase::Down => {
                let ended = a.ended().unwrap();
                while a.take_back().is_some() {
                    back += 1;
                }
                assert!(back == sent || back < sent && ended.rings_kept, "{back} of {sent}");
                let held = a.memory().frames().out.len();
                assert_eq!(held, ended.kept + usize::from(ended.rings_kept));
                assert!(a.memory().sart.held() <= ended.kept);
                return;
            }
            _ => {}
        }
    }
    panic!("never came down: {:?}", a.phase());
});
