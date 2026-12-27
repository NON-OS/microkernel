// NONOS Operating System (AGPL-3.0-or-later)

//! The serving loop: one request answered per pass (answer.rs), then the
//! link clock and a step of the background scan (after.rs).

use nonos_libc::{ipc_recv_from, ipc_reply};
use nonos_wifi_core::netif::{wire, MAX_RESPONSE};

use crate::setup::Mapped;
use crate::status;

use super::after::after_pass;
use super::again::{retries, Again};
use super::answer::answer;
use super::connect::{self, Session};
use super::gone::check_gone;
use super::radio::{build_radio, Radio};
use super::scanner::Scanner;
use super::tuning::{IDLE_TIMEOUT_MS, SERVICE_INBOX};
use super::Stage;

/// Serve forever. Takes the mapped chip if bring-up got that far, and the stage it
/// reached. This never exits and never hangs: even a failed bring-up keeps the
/// service registered and answers the panel with the stage, which is the only
/// diagnostic a machine without a serial port has. A radio that did not come up
/// is brought up again by `bring_up` after a growing rest (`again`).
pub fn run(mapped: Option<Mapped>, stage: Stage, bring_up: fn() -> (Option<Mapped>, Stage)) -> ! {
    let (mut radio, mut stage, left) = build_radio(mapped, stage);
    let mut again = schedule(&radio, stage, left, None);
    /*
     * A warm reboot does not power the card down, so a BSSID and the linked
     * network type a join of the last boot set can still be in the MAC. The
     * radio starts unbound from any BSS, as rtw88 sets RTW_NET_NO_LINK when
     * its interface comes up, so the scan hears every network.
     */
    if let Radio::Up(up) = &radio {
        connect::set_media_no_link(&up.regs);
    }
    let mut session: Option<Session> = None;
    let mut scanner = Scanner::new();
    status::line(b"[rtl8821ce] serving net_core\n");

    let mut rx = [0u8; wire::HDR_LEN + wire::MAX_FRAME];
    let mut tx = [0u8; MAX_RESPONSE];
    loop {
        // Reply to the pid of the sender, not a shared reply endpoint: net_core and the
        // panel both call this driver, and a fixed endpoint routes answers by a
        // FIFO that crosses under concurrent callers, so net_core link-status
        // reply could land in the inbox of the panel.
        let mut sender_pid = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], IDLE_TIMEOUT_MS, &mut sender_pid, None);
        // A receive that failed at once sleeps in recv_ready, so the scan's
        // pass below keeps its pace and holds no core.
        if nonos_libc::recv_ready(n) && sender_pid != 0 {
            let req = &mut rx[..n as usize];
            let len = answer(req, sender_pid, &mut radio, &mut session, &scanner, stage, &mut tx);
            let _ = ipc_reply(sender_pid, &tx[..len]);
        }
        after_pass(&mut radio, &mut session, &mut scanner);
        check_gone(&mut radio, &mut session, &mut stage);
        if let Some(due) = again.filter(|a| crate::clock::now_ms() >= a.at_ms) {
            let (mapped, reached) = bring_up();
            let left;
            (radio, stage, left) = build_radio(mapped, reached);
            if let Radio::Up(up) = &radio {
                status::line(b"[rtl8821ce] radio up after a rest\n");
                connect::set_media_no_link(&up.regs);
            }
            again = schedule(&radio, stage, left, Some(due));
        }
    }
}

/// A radio left down at a stage that is tried again gives its chip back and
/// is due again after the next rest; any other needs nothing.
pub(super) fn schedule(
    radio: &Radio,
    stage: Stage,
    left: Option<Mapped>,
    last: Option<Again>,
) -> Option<Again> {
    if let Some(m) = &left {
        if matches!(radio, Radio::Down) && retries(stage) {
            crate::setup::release(m);
        }
    }
    (matches!(radio, Radio::Down) && retries(stage))
        .then(|| Again::after(crate::clock::now_ms(), last))
}
