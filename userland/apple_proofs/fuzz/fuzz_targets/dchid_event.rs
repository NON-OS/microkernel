// NONOS Operating System (AGPL-3.0-or-later)
//! MTP HID events and reports from any bytes: nothing panics; every
//! interface named is below 16; a report data and the bytes of every block lie
//! inside the input; no block follows a terminator; and the blocks end.

#![no_main]

use apple_proofs::apple::dchid_event::*;
use apple_proofs::apple::dchid_frame::{Packet, CHANNEL_REPORT};
use libfuzzer_sys::fuzz_target;

fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (i >= o && i + inner.len() <= o + outer.len())
}

fn check(data: &[u8], e: Event<'_>) {
    match e {
        Event::Init { iface, name, blocks, .. } => {
            assert!(iface < 16 && name.len() <= 16 && inside(data, name));
            let mut done = false;
            for b in blocks.take(data.len() + 1) {
                assert!(!done, "a block after the terminator");
                match b {
                    Block::Descriptor(d) | Block::Product(Some(d)) => assert!(inside(data, d)),
                    Block::GpioRequest { name, .. } => {
                        assert!(inside(data, name) && name.len() <= 32)
                    }
                    Block::Terminator => done = true,
                    Block::Product(None) | Block::Unknown(_) => {}
                }
            }
            assert!(blocks.count() <= data.len() / 4, "blocks that never end");
        }
        Event::Ready { iface } | Event::Gpio { iface, .. } => assert!(iface < 16),
        Event::Call { iface, name } => assert!(iface < 16 && name.len() == 8 && inside(data, name)),
        Event::Other(_) => {}
    }
}

fuzz_target!(|data: &[u8]| {
    if let Some(e) = event(data) {
        check(data, e);
    }
    let Some((&iface, body)) = data.split_first() else { return };
    let p = Packet { channel: CHANNEL_REPORT, seq: 0, iface: iface % 16, body };
    match inbound(p) {
        Some(Inbound::Report { iface, data: d }) => assert!(iface != 0 && inside(body, d)),
        Some(Inbound::Event(e)) => check(body, e),
        None => {}
    }
});
