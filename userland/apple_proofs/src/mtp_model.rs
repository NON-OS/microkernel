// NONOS Operating System (AGPL-3.0-or-later)
//! MTP across its DockChannel: what it sends goes through the pump, whole
//! packets at once, and the commands it is sent are kept and answered when
//! the test says so.

use crate::apple::dchid_frame::{decode, rest_len, sub_header, CHANNEL_CMD, CHANNEL_REPORT};
use crate::apple::dchid_heard::Note;
use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dchid_start::{Action, Phase, Start, COMM_FLAGS};
use crate::apple::dockchannel::Channel;
use crate::mtp_model_fifo::Fifo;

pub const KEYBOARD: u8 = 2;
const STM: u8 = 3;

/// The announcement of an interface, asking for the line `gpio`.
pub fn init(iface: u8, name: &str, gpio: Option<u16>) -> Vec<u8> {
    let mut d = vec![0xf0, 0, 0, iface];
    d.extend(name.bytes().chain([0; 16]).take(16));
    d.extend([0, 0]);
    if let Some(id) = gpio {
        d.extend([1, 0, 36, 0, 0, 0]);
        d.extend(id.to_le_bytes());
        d.extend([0; 32]);
    }
    d
}

#[derive(Default)]
pub struct Mtp {
    fifo: Fifo,
    pump: Pump,
    pub start: Start,
    now: u64,
    sent: Vec<Vec<u8>>,
    reports: usize,
    pub said: Vec<Note>,
    pub pulses: Vec<(u8, u16)>,
}

impl Mtp {
    /// STM and the keyboard announced, enabled and ready.
    pub fn with_a_keyboard() -> Self {
        let mut m = Mtp::default();
        for (i, name) in [(STM, "stm"), (KEYBOARD, "keyboard")] {
            m.event(&init(i, name, None));
            m.answer_all();
            m.event(&[0xf1, i]);
        }
        m
    }

    fn packet(&mut self, ret: u8, channel: u8, seq: u8, iface: u8, flags: u8, data: &[u8]) {
        self.put(ret, channel, seq, iface, flags, data);
        self.step();
    }

    /// A packet in the FIFO, not looked at yet.
    fn put(&mut self, ret: u8, channel: u8, seq: u8, iface: u8, flags: u8, data: &[u8]) {
        let len = (data.len() as u16).to_le_bytes();
        let mut body = vec![flags, 0, len[0], len[1], ret, 0, 0, 0];
        body.extend_from_slice(data);
        body.resize(body.len().next_multiple_of(4), 0);
        let len = (body.len() as u16).to_le_bytes();
        let mut p = vec![8, channel, len[0], len[1], seq, iface, 0, 0];
        p.extend(body);
        let words = p.chunks(4).map(|w| u32::from_le_bytes(w.try_into().unwrap()));
        let sum = words.fold(0u32, u32::wrapping_add);
        p.extend((!sum).to_le_bytes());
        self.fifo.inbound.borrow_mut().extend(p);
    }

    /// Steps until nothing waits; none may fail.
    fn step(&mut self) {
        let ch = Channel::new(&self.fifo, 0x800).unwrap();
        let (reports, said, pulses) = (&mut self.reports, &mut self.said, &mut self.pulses);
        let mut more = true;
        while more {
            let act = |a| match a {
                Action::Say(n) => said.push(n),
                Action::PulseGpio { iface, gpio } => pulses.push((iface, gpio)),
            };
            let report = |_, i, _: &[u8]| *reports += usize::from(i == KEYBOARD);
            more = self.pump.step(&ch, &mut self.start, self.now, report, act).expect("it ended");
        }
    }

    pub fn pump(&self) -> &Pump {
        &self.pump
    }

    /// A header out of form.
    pub fn garble(&mut self) {
        self.fifo.inbound.borrow_mut().extend([0xff; 8]);
        self.step();
    }

    pub fn event(&mut self, d: &[u8]) {
        self.packet(0, CHANNEL_REPORT, 0, 0, 0, d);
    }

    /// Answer the command that is out; false when none is.
    pub fn answer(&mut self) -> bool {
        self.answer_with(0)
    }

    /// Answer the command that is out, behind `before`, with the next look only
    /// `ns` later; the last `left` bytes come after that look.
    pub fn answer_late(&mut self, before: &[&[u8]], ns: u64, left: usize) {
        self.step();
        let out = std::mem::take(&mut *self.fifo.out.borrow_mut());
        let first = out[16];
        before.iter().for_each(|d| self.put(0, CHANNEL_REPORT, 0, 0, 0, d));
        self.put(0, CHANNEL_CMD, out[4], out[5], COMM_FLAGS, &[first]);
        let there = self.fifo.inbound.borrow().len() - left;
        let rest = self.fifo.inbound.borrow_mut().split_off(there);
        self.now += ns;
        self.step();
        self.fifo.inbound.borrow_mut().extend(rest);
        self.step();
    }

    /// The same, with `retcode`.
    pub fn answer_with(&mut self, retcode: u8) -> bool {
        self.step();
        let out = std::mem::take(&mut *self.fifo.out.borrow_mut());
        if out.is_empty() {
            return false;
        }
        let rest = rest_len(out[..8].try_into().unwrap()).expect("a header");
        assert_eq!(out.len(), 8 + rest, "one command at a time");
        let p = decode(&out).expect("a packet");
        self.sent.push(sub_header(p.body).unwrap().1.to_vec());
        let first = out[16];
        self.packet(retcode, CHANNEL_CMD, out[4], out[5], COMM_FLAGS, &[first]);
        true
    }

    pub fn answer_all(&mut self) {
        while self.answer() {}
    }

    /// The commands sent, after the one that is out is answered.
    pub fn take_sent(&mut self) -> Vec<Vec<u8>> {
        self.answer();
        std::mem::take(&mut self.sent)
    }

    /// The command that is out is never answered.
    pub fn silence(&mut self) {
        self.now += COMMAND_NS;
        self.fifo.out.borrow_mut().clear();
        self.step();
    }

    pub fn keyboard_types(&mut self) -> bool {
        let before = self.reports;
        self.packet(0, CHANNEL_REPORT, 0, KEYBOARD, 0, &[1, 0, 0, 4, 0, 0, 0, 0, 0, 0]);
        let phase = self.start.ifaces[usize::from(KEYBOARD)].unwrap().phase;
        phase == Phase::Ready && self.reports == before + 1
    }
}
