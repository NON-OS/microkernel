// NONOS Operating System (AGPL-3.0-or-later)
//! A stick let go because driver.xhci0 did not answer is the controller's
//! failure, not the stick's: it comes back in seconds however often it
//! happens, and none of it counts toward the rest a failing stick's port
//! takes (scan/ports.rs, xhci/heard.rs). The port's rest doubled from 5 s to
//! 80 s, past the block layer's 15 s and the disk probe's minute, and a
//! slow controller lost the boot disk. A stick's own failures still back
//! off, and a write the host did not answer is never sent a second time.

use crate::clock::at;
use crate::fixture::{one_sector, ready_unit, sense};
use crate::protocol::{E_BUSY, OP_BLK_WRITE};
use crate::scan::Medium;
use crate::server::serve::Server;
use crate::serving::{ask, idle, read, until_ready};
use crate::sticks::bound;
use crate::xhci::heard_rule::{after, HOST_ANSWERS_MS};
use crate::xhci::{device, enable_slot, setup, unanswered, Answer};

/// Longer than the 12 s a call waits: the host gives no reply at all.
const HOST_GONE_MS: u64 = 60_000;

fn ready(server: &Server) -> bool {
    matches!(server.scanner.medium, Medium::Ready(_))
}

/// The host stops answering until the served stick is let go.
fn host_silent_until_let_go(server: &mut Server) {
    setup(|d| d.silent_ms = Some(HOST_GONE_MS));
    for _ in 0..20 {
        if !ready(server) {
            break;
        }
        let _ = read(server);
    }
    assert!(!ready(server), "let go while the host gave no reply: {:?}", server.scanner.report);
}

/// The host answers again, the stick behind it ready.
fn host_back() {
    setup(|d| (d.silent_ms, d.answers) = (None, ready_unit(1000).into_iter().collect()));
}

/// How long from the host answering again to the stick served.
fn back_in(server: &mut Server) -> u64 {
    let t = at();
    until_ready(server, 2_000);
    at() - t
}

#[test]
fn a_stick_the_host_left_unanswered_comes_back_in_seconds_every_time() {
    let mut server = bound(1000);
    let mut gaps = vec![];
    for _ in 0..9 {
        host_silent_until_let_go(&mut server);
        host_back();
        gaps.push(back_in(&mut server));
    }
    assert!(gaps.iter().all(|&g| g < 5_000), "back in seconds each time: {gaps:?}");
}

#[test]
fn a_host_silent_for_a_while_after_the_let_go_is_asked_again_within_seconds() {
    let mut server = bound(1000);
    let mut gaps = vec![];
    for _ in 0..6 {
        host_silent_until_let_go(&mut server);
        // The search finds the host silent still, for a while.
        for _ in 0..10 {
            idle(&mut server);
        }
        assert!(!ready(&server));
        host_back();
        gaps.push(back_in(&mut server));
    }
    assert!(gaps.iter().all(|&g| g < 5_000), "asked again within seconds: {gaps:?}");
}

#[test]
fn a_sticks_own_failures_back_off_after_the_host_was_slow() {
    let mut server = bound(1000);
    for _ in 0..3 {
        host_silent_until_let_go(&mut server);
        host_back();
        until_ready(&mut server, 2_000);
    }
    let ok = || Answer::Csw { residue: 0, status: 0 };
    let check = || Answer::Csw { residue: 0, status: 1 };
    let mut binds = vec![];
    for _ in 0..2_000 {
        if binds.len() == 5 {
            break;
        }
        if ready(&server) {
            binds.push(at());
            let failed = [check(), Answer::Data(sense(0x03, 0x11)), ok()];
            let not_ready = [check(), Answer::Data(sense(0x02, 0x04)), ok(), ok()];
            let next = failed.into_iter().chain(not_ready).chain(ready_unit(1000));
            setup(|d| d.answers = next.collect());
            let _ = read(&mut server);
        }
        idle(&mut server);
    }
    assert_eq!(binds.len(), 5, "bound five times: {:?}", server.scanner.report);
    let gaps: Vec<u64> = binds.windows(2).map(|w| w[1] - w[0]).collect();
    // As though the host had never been slow: none of that was counted.
    assert!(gaps[..2].iter().all(|&g| g < 1_000), "bound again at once at first: {gaps:?}");
    assert!(gaps[2] >= 5_000 && gaps[3] >= 10_000, "a stick's own failures back off: {gaps:?}");
}

#[test]
fn a_write_the_host_did_not_answer_is_never_sent_again() {
    let mut server = bound(1000);
    setup(|d| (d.silent_ms, d.commands) = (Some(HOST_GONE_MS), vec![]));
    let mut body = one_sector(7);
    body.extend_from_slice(&[0xAA; 512]);
    let status = ask(&mut server, 0, OP_BLK_WRITE, &body).status;
    assert!(status < 0 && status != E_BUSY, "failed whole, not asked again: {status}");
    for _ in 0..20 {
        if !ready(&server) {
            break;
        }
        let _ = read(&mut server);
    }
    host_back();
    until_ready(&mut server, 2_000);
    for _ in 0..50 {
        idle(&mut server);
    }
    let writes = device(|d| d.commands.iter().filter(|&&c| c == 0x2A).count());
    assert_eq!(writes, 0, "the write the host left unanswered is not sent again");
}

#[test]
fn only_a_call_given_the_hosts_whole_time_with_no_reply_is_the_hosts() {
    assert!(after(false, false, HOST_ANSWERS_MS), "no reply in the host's time");
    assert!(!after(true, true, 1), "any reply says the host is there");
    // A window that cut the call short says neither.
    assert!(!after(false, false, HOST_ANSWERS_MS - 1));
    assert!(after(true, false, 6_000));
}

#[test]
fn the_drivers_own_call_hears_a_silent_host_and_a_reply() {
    setup(|d| d.silent_ms = Some(HOST_GONE_MS));
    assert!(enable_slot(1).is_err());
    assert!(unanswered(), "no reply in the host's whole time");
    setup(|d| d.silent_ms = None);
    assert!(enable_slot(1).is_ok());
    assert!(!unanswered(), "a reply says the host is there");
}
