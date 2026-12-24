// NONOS Operating System (AGPL-3.0-or-later)
//! The HID transport of MTP run over a model DockChannel: packets that arrive
//! a few bytes at a time are taken whole; the announcement of STM brings its
//! enable out and the reply closes it; the report of a device reaches the
//! caller; a packet of a wrong sum or a header out of form is counted and
//! dropped and the next one read; and a command unanswered for a second
//! fails.

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::apple::dchid_frame::{CHANNEL_CMD, CHANNEL_REPORT};
use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dchid_start::{Phase, Start};
use crate::apple::dockchannel::*;

#[derive(Default)]
struct Fifo {
    inbound: RefCell<VecDeque<u8>>,
    out: RefCell<Vec<u8>>,
    /// Bytes RX_COUNT admits to at a time.
    trickle: u32,
}

impl ChannelRegs for &Fifo {
    fn read32(&self, r: ChanReg) -> u32 {
        let mut q = self.inbound.borrow_mut();
        match r {
            DATA_TX_FREE => 0x800,
            DATA_RX_COUNT => (q.len() as u32).min(self.trickle),
            DATA_RX32 => u32::from_le_bytes([0; 4].map(|_| q.pop_front().unwrap_or(0))),
            DATA_RX8 => u32::from(q.pop_front().unwrap_or(0)) << 8,
            _ => 0,
        }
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

/// A packet on `channel` to interface `iface`: an input report sub-header
/// (flags 0) carrying `data`, padded to words, and its sum.
fn packet(channel: u8, seq: u8, iface: u8, flags: u8, data: &[u8]) -> Vec<u8> {
    let mut body = vec![flags, 0, data.len() as u8, (data.len() >> 8) as u8, 0, 0, 0, 0];
    body.extend_from_slice(data);
    body.resize(body.len().next_multiple_of(4), 0);
    let mut p = vec![8, channel, body.len() as u8, (body.len() >> 8) as u8, seq, iface, 0, 0];
    p.extend(body);
    let sum =
        p.chunks(4).fold(0u32, |s, w| s.wrapping_add(u32::from_le_bytes(w.try_into().unwrap())));
    p.extend(0xffff_ffffu32.wrapping_sub(sum).to_le_bytes());
    p
}

fn stm_init() -> Vec<u8> {
    let mut d = vec![0xf0, 0, 0, 1];
    let mut n = [0u8; 16];
    n[..3].copy_from_slice(b"stm");
    d.extend(n);
    d.extend([0, 0]);
    d
}

fn run(f: &Fifo, pump: &mut Pump, s: &mut Start, now: u64, reports: &mut Vec<(u8, u8, Vec<u8>)>) {
    let ch = Channel::new(f, 0x800).unwrap();
    for _ in 0..64 {
        pump.step(&ch, s, now, |k, i, d| reports.push((k, i, d.to_vec())), |_| {}).unwrap();
    }
}

#[test]
fn packets_a_few_bytes_at_a_time_start_stm_and_bring_reports() {
    let f = Fifo { trickle: 3, ..Fifo::default() };
    let (mut pump, mut s, mut reports) = (Pump::default(), Start::default(), Vec::new());
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 0, 0, &stm_init()));
    run(&f, &mut pump, &mut s, 0, &mut reports);
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Enabling);
    assert_eq!(f.out.borrow()[..2], [8, CHANNEL_CMD], "the enable went out");
    f.inbound.borrow_mut().extend(packet(CHANNEL_CMD, 0, 0, 0x80, &[0xb4]));
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 2, 0, &[1, 0, 4, 0]));
    run(&f, &mut pump, &mut s, 1, &mut reports);
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Enabled);
    assert_eq!(reports, [(2, 2, vec![1, 0, 4, 0])]);
    assert_eq!(pump.refused, 0);
}

#[test]
fn a_refused_packet_is_counted_and_the_next_one_read() {
    let f = Fifo { trickle: 0x800, ..Fifo::default() };
    let (mut pump, mut s, mut reports) = (Pump::default(), Start::default(), Vec::new());
    let mut bad_sum = packet(CHANNEL_REPORT, 0, 2, 0, &[9; 4]);
    let last = bad_sum.len() - 1;
    bad_sum[last] ^= 1;
    f.inbound.borrow_mut().extend(bad_sum);
    f.inbound.borrow_mut().extend([9, 0x12, 0, 0, 0, 2, 0, 0]);
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 3, 0, &[7; 4]));
    run(&f, &mut pump, &mut s, 0, &mut reports);
    assert_eq!((pump.refused, reports), (2, vec![(2, 3, vec![7; 4])]));
}

#[test]
fn a_command_unanswered_for_a_second_fails() {
    let f = Fifo { trickle: 0x800, ..Fifo::default() };
    let (mut pump, mut s, mut reports) = (Pump::default(), Start::default(), Vec::new());
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 0, 0, &stm_init()));
    run(&f, &mut pump, &mut s, 0, &mut reports);
    run(&f, &mut pump, &mut s, COMMAND_NS - 1, &mut reports);
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Enabling);
    run(&f, &mut pump, &mut s, COMMAND_NS, &mut reports);
    assert_eq!(s.ifaces[1].unwrap().phase, Phase::Failed);
}

#[test]
fn an_interfaces_descriptor_goes_up_before_its_reports() {
    let f = Fifo { trickle: 0x800, ..Fifo::default() };
    let (mut pump, mut s, mut reports) = (Pump::default(), Start::default(), Vec::new());
    let mut init = stm_init();
    init[3] = 2;
    init[4..20].copy_from_slice(b"keyboard\0\0\0\0\0\0\0\0");
    init.extend([0, 0, 3, 0, 0x05, 0x01, 0x09]);
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 0, 0, &init));
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 2, 0, &[1, 2, 3, 4]));
    run(&f, &mut pump, &mut s, 0, &mut reports);
    assert_eq!(reports, [(1, 2, vec![0x05, 0x01, 0x09]), (2, 2, vec![1, 2, 3, 4])]);
}

#[test]
fn a_step_says_whether_it_took_a_packet() {
    let f = Fifo { trickle: 0x800, ..Fifo::default() };
    let (mut pump, mut s) = (Pump::default(), Start::default());
    let mut bad_sum = packet(CHANNEL_REPORT, 0, 3, 0, &[9; 4]);
    bad_sum[8] ^= 1;
    f.inbound.borrow_mut().extend(packet(CHANNEL_REPORT, 0, 2, 0, &[7; 4]));
    f.inbound.borrow_mut().extend(bad_sum);
    f.inbound.borrow_mut().extend([8, CHANNEL_REPORT]);
    let ch = Channel::new(&f, 0x800).unwrap();
    let took = [(); 3].map(|()| pump.step(&ch, &mut s, 0, |_, _, _| {}, |_| {}).unwrap());
    assert_eq!(took, [true, true, false], "a refused packet is out of the way too");
}
