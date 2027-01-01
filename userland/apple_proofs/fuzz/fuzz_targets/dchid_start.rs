// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the HID transport under any sequence of events, replies,
//! timeouts and sends: it never panics; at most one command is out at a
//! time; every command sent is a feature report set to interface 0 that
//! decodes; an interface is enabled exactly when it was announced
//! whole, whatever the others say; and a command is closed only by a reply of its sequence or a timeout.

#![no_main]

use apple_proofs::apple::dchid_event::{event, Event};
use apple_proofs::apple::dchid_frame::{decode, sub_header, Packet, CHANNEL_CMD};
use apple_proofs::apple::dchid_start::*;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut s = Start::default();
    let mut out = [0u8; 128];
    let (mut open, mut seq, mut whole) = (false, 0u8, [false; 16]);
    let mut rest = data;
    while let Some((&op, tail)) = rest.split_first() {
        let n = usize::from(op >> 3).min(tail.len());
        let (arg, tail) = tail.split_at(n);
        rest = tail;
        match op & 7 {
            0 | 1 => {
                if let Some(e) = event(arg) {
                    if let Event::Init { iface, more: false, .. } = e {
                        whole[usize::from(iface)] = true;
                    }
                    let _ = s.event(e, arg);
                }
            }
            2 => {
                if let Some(n) = s.next_command(&mut out) {
                    assert!(!open, "two commands out");
                    let p = decode(&out[..n]).expect("a command decodes");
                    let (flags, msg, _) = sub_header(p.body).unwrap();
                    assert_eq!(
                        (p.channel, p.iface, flags, p.seq),
                        (CHANNEL_CMD, 0, COMM_FLAGS, seq)
                    );
                    open = true;
                    let _ = msg;
                }
            }
            3 => {
                let p = Packet {
                    channel: CHANNEL_CMD,
                    seq: arg.first().copied().unwrap_or(0),
                    iface: 0,
                    body: arg.get(1..).unwrap_or(&[]),
                };
                if s.reply(p).is_some() {
                    assert!(open && p.seq == seq, "closed by another's reply");
                    (open, seq) = (false, seq.wrapping_add(1));
                }
            }
            _ => {
                s.timed_out();
                if open {
                    (open, seq) = (false, seq.wrapping_add(1));
                }
            }
        }
        for (f, whole) in s.ifaces.iter().zip(whole) {
            let asked = f.is_some_and(|f| f.phase != Phase::Announcing);
            assert_eq!(asked, whole, "{f:?}");
        }
    }
});
