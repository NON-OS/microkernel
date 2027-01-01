// NONOS Operating System (AGPL-3.0-or-later)
//! Any events of MTP, asks of the host in their full forms among them,
//! answered or left unanswered, with STM and a keyboard up: none ends the
//! transport; the keyboard stays ready and its reports come through; a call is
//! never carried out and a line never worked; and an interface announced
//! after all of them is enabled, and the queue empties.

#![no_main]

use apple_proofs::apple;
use libfuzzer_sys::fuzz_target;

#[path = "../../src/mtp_model.rs"]
mod mtp_model;
#[path = "../../src/mtp_model_fifo.rs"]
mod mtp_model_fifo;

use apple::dchid_start::Phase;
use mtp_model::{init, Mtp, KEYBOARD};

const LATE: usize = 15;

fuzz_target!(|data: &[u8]| {
    let mut m = Mtp::with_a_keyboard();
    let mut rest = data;
    while let Some((&op, tail)) = rest.split_first() {
        let (arg, tail) = tail.split_at(usize::from(op >> 3).min(tail.len()));
        rest = tail;
        let mut event = arg.to_vec();
        match op & 7 {
            0 => m.silence(),
            1 => m.answer_all(),
            2 => {
                event.resize(20, 0);
                event[0] = 0xa0;
                event[5..8].fill(0);
                m.event(&event);
            }
            3 => {
                let mut call = vec![0; 28];
                let n = arg.len().min(24);
                call[..n].copy_from_slice(&arg[..n]);
                call[0] = 0xb5;
                call[24] = (arg.len() - n) as u8;
                call.extend(&arg[n..]);
                m.event(&call);
            }
            4 => m.event(&init(arg.first().map_or(1, |b| b % 15), "multi-touch", Some(7))),
            _ => m.event(&event),
        }
    }
    assert!(m.keyboard_types() && m.pulses.is_empty());
    assert!(m.start.ifaces[usize::from(KEYBOARD)].unwrap().name() == b"keyboard");
    if m.start.ifaces[LATE].is_none() {
        m.event(&init(LATE as u8, "late", None));
        m.answer_all();
        assert_eq!(m.start.ifaces[LATE].unwrap().phase, Phase::Enabled);
        assert!(m.start.idle());
    }
});
