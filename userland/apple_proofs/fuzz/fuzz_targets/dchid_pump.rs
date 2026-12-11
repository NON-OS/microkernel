// NONOS Operating System (AGPL-3.0-or-later)
//! The HID transport of MTP run over a DockChannel whose registers answer
//! anything and a clock that jumps: it never panics; every report handed
//! up names an interface from 1 to 15 and fits the body of a packet; whatever
//! it writes out is whole command packets, in order, each of which decodes.

#![no_main]

use std::cell::RefCell;

use apple_proofs::apple::dchid_frame::{decode, rest_len, CHANNEL_CMD, HDR_LEN};
use apple_proofs::apple::dchid_pump::Pump;
use apple_proofs::apple::dchid_start::Start;
use apple_proofs::apple::dockchannel::*;
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    out: RefCell<Vec<u8>>,
}

impl ChannelRegs for &Scripted<'_> {
    fn read32(&self, _: ChanReg) -> u32 {
        let mut d = self.data.borrow_mut();
        let mut v = [0u8; 4];
        let k = d.len().min(4);
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u32::from_le_bytes(v)
    }
    fn write32(&self, r: ChanReg, v: u32) {
        if r == DATA_TX32 {
            self.out.borrow_mut().extend(v.to_le_bytes());
        }
    }
    fn write8(&self, _: ChanReg, v: u8) {
        self.out.borrow_mut().push(v);
    }
}

fuzz_target!(|data: &[u8]| {
    let regs = Scripted { data: RefCell::new(data), out: RefCell::default() };
    let ch = Channel::new(&regs, 0x800).unwrap();
    let (mut pump, mut s) = (Pump::default(), Start::default());
    let mut now = 0u64;
    for _ in 0..512 {
        if regs.data.borrow().is_empty() {
            break;
        }
        now = now.wrapping_add(u64::from(data.len() as u32) << 20);
        let r = pump.step(
            &ch,
            &mut s,
            now,
            |_kind, iface, d| assert!((1..16).contains(&iface) && d.len() <= 0xfffc),
            |_| {},
        );
        if r.is_err() {
            break;
        }
    }
    // What went out parses as whole command packets, back to back.
    let out = regs.out.borrow();
    let mut at = 0;
    while at + HDR_LEN <= out.len() {
        let hdr: [u8; HDR_LEN] = out[at..at + HDR_LEN].try_into().unwrap();
        let n = HDR_LEN + rest_len(&hdr).expect("a header the pump wrote");
        if at + n > out.len() {
            break;
        }
        let p = decode(&out[at..at + n]).expect("a packet the pump wrote");
        assert_eq!((p.channel, p.iface), (CHANNEL_CMD, 0));
        at += n;
    }
});
