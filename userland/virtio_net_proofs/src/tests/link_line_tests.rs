// NONOS Operating System (AGPL-3.0-or-later)
//! The console on a link that comes and goes: net_core asks every second,
//! and the first answer and each change are said once, naming the card. A
//! device that reports no link status is up, and said so once.

use super::drive::{call, driver, status};
use super::harness::Dev;
use crate::protocol::{OP_LINK_STATUS, RESP_HDR_LEN};
use crate::regs::with;

const UP: &str = "virtio-net: link up\n";
const DOWN: &str = "virtio-net: link down: the host reports no link on this network device\n";

/// One OP_LINK_STATUS through the dispatch: the byte it answers, and the
/// console lines it wrote.
fn ask(d: &mut crate::setup::Driver) -> (u8, Vec<String>) {
    let _ = nonos_libc::take_logged();
    let (_, reply) = call(d, OP_LINK_STATUS, &[]);
    let reply = reply.expect("a reply");
    assert_eq!(status(&reply), 0);
    (reply[RESP_HDR_LEN + 4], nonos_libc::take_logged())
}

#[test]
fn each_change_of_the_link_is_said_once() {
    let (rx, tx) = (Dev::rx(), Dev::tx());
    let mut d = driver(&rx, &tx);
    assert_eq!(ask(&mut d), (1, vec![UP.into()]), "the first answer");
    assert_eq!(ask(&mut d), (1, vec![]), "the same, unsaid");
    with(|m| m.link = 0);
    assert_eq!(ask(&mut d), (0, vec![DOWN.into()]));
    assert_eq!(ask(&mut d), (0, vec![]));
    with(|m| m.link = 1);
    assert_eq!(ask(&mut d), (1, vec![UP.into()]), "back up");
}

#[test]
fn a_device_with_no_link_status_is_up_and_said_so_once() {
    let (rx, tx) = (Dev::rx(), Dev::tx());
    let mut d = driver(&rx, &tx);
    d.status_supported = false;
    with(|m| m.link = 0);
    assert_eq!(ask(&mut d), (1, vec![UP.into()]));
    assert_eq!(ask(&mut d), (1, vec![]));
}

/// A device pulled out reads all ones, LINK_UP among them: it is down, said
/// once in its own words, and said up again if it answers again.
#[test]
fn a_device_whose_status_reads_all_ones_is_gone_and_down() {
    const GONE: &str = "virtio-net: link down: the device does not answer, its status reads as one pulled out does\n";
    let (rx, tx) = (Dev::rx(), Dev::tx());
    let mut d = driver(&rx, &tx);
    assert_eq!(ask(&mut d), (1, vec![UP.into()]));
    with(|m| m.link = u16::MAX);
    assert!(!d.link_up());
    assert_eq!(ask(&mut d), (0, vec![GONE.into()]));
    assert_eq!(ask(&mut d), (0, vec![]), "said once");
    with(|m| m.link = 0);
    assert_eq!(ask(&mut d), (0, vec![DOWN.into()]), "a device back with no link");
    with(|m| m.link = 1);
    assert_eq!(ask(&mut d), (1, vec![UP.into()]));
}
