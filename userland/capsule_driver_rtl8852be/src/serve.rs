// NONOS Operating System (AGPL-3.0-or-later)

//! Serving: one request answered per pass, then the work of the station between
//! requests. the link operations of net_core are served to net.core owner
//! alone (`nonos_wifi_core::netif::gate`): the link puts raw frames on the
//! air. Everything else (the Wi-Fi control family, the status op that
//! carries the stage) goes to the shared station. A bring-up that stopped
//! still serves, so the panel can read how far it got.

use crate::again::{next_rest, retries};
use crate::radio::Station;
use crate::stage::Stage;
use crate::start::Up;
use crate::station::CapsuleEnv;
use crate::status;
use nonos_libc::{ipc_recv_from, ipc_reply, slice::service::service_lookup_into};
use nonos_wifi_core::netif::{is_link, link_admits, refuse_link, wire, MAX_RESPONSE};
use nonos_wifi_core::softmac::SoftStation;

/// The service inbox of the driver.
const SERVICE_INBOX: u64 = 0;
/// How long a pass waits for a request before the idle work of the station.
const IDLE_TIMEOUT_MS: u64 = 100;
const NET_CORE: &[u8] = b"net.core";

/// Which process owns net.core now, asked per link request so a restarted
/// net.core is followed.
fn net_core_pid() -> Option<u32> {
    let mut pid = 0u32;
    let found = service_lookup_into(NET_CORE, None, Some(&mut pid));
    (found >= 0 && pid != 0).then_some(pid)
}

pub fn run(up: Option<Up>, stage: Stage) -> ! {
    let mut down = up.is_none() && retries(stage);
    let radio = up.map(Station::new);
    let mut sta = SoftStation::new(radio, CapsuleEnv, stage as u8);
    // A radio that did not come up is brought up again after a growing rest
    // (again.rs); the chip was given back whole each time.
    let mut rest = next_rest(None);
    let mut due = crate::clock::now_ms().saturating_add(rest);
    status::line(b"[rtl8852be] serving\n");
    let mut rx = [0u8; wire::HDR_LEN + wire::MAX_FRAME];
    let mut tx = [0u8; MAX_RESPONSE];
    loop {
        let mut sender = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], IDLE_TIMEOUT_MS, &mut sender, None);
        if n > 0 && sender != 0 {
            let req = &rx[..(n as usize).min(rx.len())];
            let len = if is_link(req) && !link_admits(sender, net_core_pid()) {
                refuse_link(req, &mut tx)
            } else {
                sta.handle(req, &mut tx)
            };
            let _ = ipc_reply(sender, &tx[..len]);
        }
        sta.tick();
        if down && crate::clock::now_ms() >= due {
            let (up, stage) = crate::start::bring_up();
            down = up.is_none() && retries(stage);
            if up.is_some() {
                status::line(b"[rtl8852be] radio up after a rest\n");
            }
            sta = SoftStation::new(up.map(Station::new), CapsuleEnv, stage as u8);
            rest = next_rest(Some(rest));
            due = crate::clock::now_ms().saturating_add(rest);
        }
    }
}
