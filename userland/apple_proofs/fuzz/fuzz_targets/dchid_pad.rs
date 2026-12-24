// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad brought up under any events, answers, silences, clock and
//! firmware: it never panics; its firmware is asked for once at most, and
//! never for an interface that asked for a GPIO while none can be pulsed;
//! what it sends is one of its four commands, in their order; it says up or
//! off once and sends nothing after; and once MTP falls silent it ends.

#![no_main]

use apple_proofs::apple::dchid_event::event;
use apple_proofs::apple::dchid_frame::{decode, sub_header, Packet, CHANNEL_CMD};
use apple_proofs::apple::dchid_pad::*;
use apple_proofs::apple::dchid_start::*;
use libfuzzer_sys::fuzz_target;

#[derive(Default)]
struct Model {
    start: Start,
    pad: Pad,
    now: u64,
    loads: usize,
    said: usize,
    /// The commands of the trackpad sent so far, each by its place.
    sent: Vec<u8>,
    /// The command out: interface, sequence, flags, first byte.
    out: Option<(u8, u8, u8, u8)>,
}

impl Model {
    /// An interface announced, asking for a GPIO or not.
    fn announce(&mut self, iface: u8, name: &[u8], gpio: bool) {
        let mut raw = vec![0xf0, 0, 0, iface];
        raw.extend(name);
        raw.resize(22, 0);
        if gpio {
            raw.extend([1, 0, 36, 0, 0, 0, 7]);
            raw.resize(64, 0);
        }
        let _ = self.start.event(event(&raw).expect("an interface"), &raw);
    }

    fn step(&mut self, load: bool) {
        let gpio = self.start.ifaces.iter().flatten().find(|f| f.name() == NAME);
        let no_line = gpio.is_some_and(|f| f.gpio.is_some()) && !self.start.gpio_pulse;
        let loads = &mut self.loads;
        let told = self.pad.step(&mut self.start, self.now, |_| {
            assert!(!no_line, "loaded without its reset line");
            *loads += 1;
            load.then_some((1 << 32, 77)).ok_or(())
        });
        assert!(self.loads <= 1);
        if told != Told::Nothing {
            self.said += 1;
        }
        assert!(self.said <= 1, "said twice");
    }

    fn send(&mut self) {
        let mut out = [0u8; 128];
        let Some(n) = self.start.next_command(&mut out) else { return };
        assert!(self.out.is_none(), "two commands out");
        let p = decode(&out[..n]).expect("a command decodes");
        let (flags, msg, _) = sub_header(p.body).unwrap();
        self.out = Some((p.iface, p.seq, flags, msg[0]));
        let place = match (msg[0], msg.get(3)) {
            (CMD_SEND_FIRMWARE, _) => 0,
            (CMD_RESET_INTERFACE, Some(0)) => 1,
            (CMD_RESET_INTERFACE, Some(2)) => 2,
            (SURFACE_REPORT, None) if flags == FEATURE_GET => 3,
            _ => return,
        };
        assert!(self.sent.last().is_none_or(|&l| l < place), "out of order");
        assert!(place == 3 || p.iface == 0);
        self.sent.push(place);
    }

    fn answer(&mut self, retcode: u8, data: &[u8]) {
        let Some((iface, seq, flags, first)) = self.out.take() else { return };
        let mut body = vec![flags, 0];
        body.extend((data.len() as u16 + 1).to_le_bytes());
        body.extend([retcode, 0, 0, 0, first]);
        body.extend(data);
        let p = Packet { channel: CHANNEL_CMD, seq, iface, body: &body };
        assert_eq!(self.start.reply(p), Some(retcode.into()));
    }
}

fuzz_target!(|data: &[u8]| {
    let mut m = Model::default();
    let Some((&how, mut rest)) = data.split_first() else { return };
    m.start.gpio_pulse = how & 1 != 0;
    m.announce(1, b"stm", false);
    m.announce(2, b"keyboard", false);
    m.announce(3, NAME, how & 4 != 0);
    while let Some((&op, tail)) = rest.split_first() {
        let n = usize::from(op >> 3).min(tail.len());
        let (arg, tail) = tail.split_at(n);
        rest = tail;
        match op & 7 {
            0 | 1 => {
                if let Some(e) = event(arg) {
                    let _ = m.start.event(e, arg);
                }
            }
            2 => m.send(),
            3 => m.answer(0, arg),
            4 => m.answer(1, arg),
            5 => {
                m.start.timed_out();
                m.out = None;
            }
            6 => m.now = m.now.saturating_add(u64::from(op >> 3) * READY_NS / 16),
            _ => m.step(how & 2 != 0),
        }
    }
    // MTP says nothing more: every command times out, and so does the pad.
    for _ in 0..32 {
        m.send();
        m.start.timed_out();
        m.out = None;
        m.now = m.now.saturating_add(READY_NS);
        m.step(how & 2 != 0);
    }
    let sent = m.sent.len();
    assert!(m.start.idle());
    m.step(true);
    assert!(m.start.idle() && m.sent.len() == sent);
    assert!(sent == 0 || m.said == 1, "it began and never ended");
});
