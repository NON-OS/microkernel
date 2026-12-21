// NONOS Operating System (AGPL-3.0-or-later)

//! The DISCOVER and REQUEST net.dhcp sends, against RFC 2131 and 2132: a
//! BOOTREQUEST whose fixed region names nothing but the transaction and the
//! hardware address, the options a client in each state must send and no
//! option that names the machine, and a buffer too small refused, whatever
//! options the message carries.

use crate::dhcp::build::BuildError;
use crate::dhcp::constants::{HEADER_LEN, MAGIC_COOKIE};
use crate::dhcp::{build_request, Message};

const MAC: [u8; 6] = [0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f];
const OFFERED: [u8; 4] = [10, 0, 2, 15];
const SERVER: [u8; 4] = [10, 0, 2, 2];

fn built(ty: u8, ip: Option<[u8; 4]>, id: Option<[u8; 4]>) -> Vec<u8> {
    let mut out = [0u8; 576];
    let n = build_request(&Message::new_request(&MAC, 0x1234_5678), ty, ip, id, &mut out)
        .expect("fits");
    out[..n].to_vec()
}

#[test]
fn the_fixed_region_names_only_the_transaction_and_the_address() {
    let m = built(1, None, None);
    assert_eq!((m[0], m[1], m[2], m[3]), (1, 1, 6, 0), "BOOTREQUEST, Ethernet, 6 bytes, no hops");
    assert_eq!(&m[4..8], &[0x12, 0x34, 0x56, 0x78], "xid");
    assert_eq!(&m[8..10], &[0, 0], "secs");
    assert_eq!(&m[10..12], &[0x80, 0], "the broadcast flag (RFC 2131 4.1)");
    assert!(m[12..28].iter().all(|&b| b == 0), "ciaddr, yiaddr, siaddr and giaddr unset");
    assert_eq!((&m[28..34], &m[34..44]), (&MAC[..], &[0u8; 10][..]), "chaddr");
    assert!(m[44..236].iter().all(|&b| b == 0), "no sname, no file");
    assert_eq!(&m[236..240], &MAGIC_COOKIE);
}

#[test]
fn a_discover_carries_its_type_and_the_parameters_asked_for() {
    let m = built(1, None, None);
    assert_eq!(&m[HEADER_LEN..], &[53, 1, 1, 55, 3, 1, 3, 6, 255]);
}

#[test]
fn a_request_carries_the_address_and_the_server_chosen() {
    // RFC 2131 4.3.2: a REQUEST in SELECTING names the server identifier and
    // the requested address.
    let m = built(3, Some(OFFERED), Some(SERVER));
    let want = [53, 1, 3, 50, 4, 10, 0, 2, 15, 54, 4, 10, 0, 2, 2, 55, 3, 1, 3, 6, 255];
    assert_eq!(&m[HEADER_LEN..], &want[..]);
}

#[test]
fn no_option_names_the_machine() {
    for m in [built(1, None, None), built(3, Some(OFFERED), Some(SERVER))] {
        let mut at = HEADER_LEN;
        while m[at] != 255 {
            assert!(![12, 60, 61, 77, 81, 97].contains(&m[at]), "option {} names it", m[at]);
            at += 2 + usize::from(m[at + 1]);
        }
    }
}

#[test]
fn a_buffer_too_small_is_refused_with_both_options() {
    let msg = Message::new_request(&MAC, 1);
    let need = HEADER_LEN + 21;
    for len in [0, HEADER_LEN, HEADER_LEN + 16, need - 1] {
        let mut out = vec![0u8; len];
        let r = build_request(&msg, 3, Some(OFFERED), Some(SERVER), &mut out);
        assert_eq!(r, Err(BuildError::OutputTooSmall), "{len} bytes");
    }
    let mut out = vec![0u8; need];
    assert_eq!(
        build_request(&msg, 3, Some(OFFERED), Some(SERVER), &mut out),
        Ok(need),
        "exactly enough"
    );
    let mut short = vec![0u8; HEADER_LEN + 8];
    assert_eq!(build_request(&msg, 1, None, None, &mut short), Err(BuildError::OutputTooSmall));
    let mut fits = vec![0u8; HEADER_LEN + 9];
    assert_eq!(build_request(&msg, 1, None, None, &mut fits), Ok(HEADER_LEN + 9));
}
