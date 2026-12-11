// NONOS Operating System (AGPL-3.0-or-later)
//! The HID packets of MTP: a command is framed as Linux frames it, its words
//! summing to 0xffffffff, and reads back with its sub-header and message;
//! a received packet with a header of another length, a body not whole
//! words, an interface past 15, too few bytes or a wrong sum is refused.

use crate::apple::dchid_frame::*;

#[test]
fn a_command_is_framed_as_linux_frames_it_and_reads_back() {
    let mut out = [0u8; 64];
    // CMD_ENABLE_INTERFACE for interface 1, as dchid_enable_interface sends.
    let n = encode_cmd(3, 0, 0x40, &[0xb4, 1], &mut out).unwrap();
    assert_eq!(n, HDR_LEN + SUB_LEN + 4 + 4);
    assert_eq!(out[..HDR_LEN], [8, CHANNEL_CMD, 12, 0, 3, 0, 0, 0]);
    assert_eq!(out[HDR_LEN..HDR_LEN + 4], [0x40, 0, 2, 0]);
    let p = decode(&out[..n]).unwrap();
    assert_eq!((p.channel, p.seq, p.iface), (CHANNEL_CMD, 3, 0));
    let (flags, msg, retcode) = sub_header(p.body).unwrap();
    assert_eq!((flags, msg, retcode), (0x40, &[0xb4, 1][..], 0));
    assert_eq!(encode_cmd(0, 0, 0, &[0; 0xfffc], &mut [0; 0x20000]), None, "past a body's length");
    assert_eq!(encode_cmd(0, 0, 0, &[1, 2], &mut [0; 8]), None, "past the buffer");
}

#[test]
fn a_received_packet_that_is_not_whole_and_right_is_refused() {
    let mut good = [0u8; 32];
    let n = encode_cmd(1, 2, 0, &[9, 9, 9, 9], &mut good).unwrap();
    let good = &good[..n];
    assert!(decode(good).is_ok());
    let cases: [(usize, u8, FrameError); 3] = [
        (0, 9, FrameError::HeaderLength(9)),
        (2, 13, FrameError::Length(13)),
        (5, 16, FrameError::Interface(16)),
    ];
    for (at, v, why) in cases {
        let mut bad = good.to_vec();
        bad[at] = v;
        assert_eq!(decode(&bad), Err(why));
    }
    assert_eq!(decode(&good[..n - 1]), Err(FrameError::Short));
    assert_eq!(decode(&good[..4]), Err(FrameError::Short));
    let mut flipped = good.to_vec();
    flipped[HDR_LEN + SUB_LEN] ^= 1;
    assert!(matches!(decode(&flipped), Err(FrameError::Checksum(_))));
    let short_sub = [0u8, 0, 9, 0, 0, 0, 0, 0, 1];
    assert_eq!(sub_header(&short_sub), None, "a sub-header longer than its body");
}
