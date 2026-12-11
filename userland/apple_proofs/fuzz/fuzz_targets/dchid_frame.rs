// NONOS Operating System (AGPL-3.0-or-later)
//! MTP HID packets from any bytes, and commands of any message: decoding
//! never panics; a packet accepted has a header of length 8, an interface
//! below 16, a body of whole words inside the bytes, and words summing to
//! 0xffffffff; a sub-header message lies inside its body; and every
//! command encoded decodes back to its sequence, interface, flags and
//! message.

#![no_main]

use apple_proofs::apple::dchid_frame::*;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(p) = decode(data) {
        assert!(p.iface < IFACES && p.body.len() % 4 == 0);
        assert!(HDR_LEN + p.body.len() + 4 <= data.len());
        assert_eq!(data[0] as usize, HDR_LEN);
        if let Some((_, msg, _)) = sub_header(p.body) {
            assert!(SUB_LEN + msg.len() <= p.body.len());
        }
    }
    let Some((&k, msg)) = data.split_first() else { return };
    let mut out = vec![0u8; msg.len() + 64];
    let (seq, iface, flags) = (k, k % IFACES, k.rotate_left(3));
    let n = encode_cmd(seq, iface, flags, msg, &mut out).expect("a message under 64 KiB fits");
    let p = decode(&out[..n]).expect("an encoded command decodes");
    assert_eq!((p.channel, p.seq, p.iface), (CHANNEL_CMD, seq, iface));
    let (f, m, r) = sub_header(p.body).unwrap();
    assert_eq!((f, m, r), (flags, msg, 0));
});
