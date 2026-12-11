// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Waiting for Tor before an install downloads: up to three
//! minutes for a circuit, each step said once (the rule of the fetcher,
//! `tor_wait`).

use nonos_libc::{mk_idle_ms, mk_ipc_call_timeout, mk_uptime_ms};

use super::tor_wait::{decide, line, read, Heard, Wait, GAP_MS, STATUS_ASK};

/// Why an install cannot download now, or None once Tor has a circuit;
/// waited for up to three minutes.
pub(super) fn down() -> Option<&'static str> {
    let since = mk_uptime_ms();
    let mut said = None;
    loop {
        let port = anon_port();
        let (heard, answered) = if port == 0 { (None, false) } else { ask(port) };
        match decide(port != 0, heard, answered, mk_uptime_ms() - since) {
            Wait::Go => return None,
            Wait::GiveUp => return Some(NOT_UP),
            Wait::Unavailable(why) => return Some(unavailable(why)),
            Wait::Again(h) => {
                /* Each step once on the log, so a slow bootstrap is seen to move. */
                if said != Some(h) {
                    let line = alloc::format!("[LINUX] waiting for Tor: {}\n", line(h));
                    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
                    said = Some(h);
                }
                mk_idle_ms(GAP_MS as u64);
            }
        }
    }
}

const NOT_UP: &str = "Tor did not build a circuit within 3 minutes";

/// `why` is the Why of net.anon, a wire value (availability_rule.rs) never
/// reused, so the numbers are matched directly rather than shared as a type.
/// The wording matches the refusal_tor.rs of capsule_model_fetch tor_unavailable.
fn unavailable(why: u8) -> &'static str {
    match why {
        1 => "Tor is unavailable: this machine has no network",
        2 => "Tor is unavailable: no directory authority answered",
        3 => "Tor is unavailable: the directory it was served could not be verified",
        4 => "Tor is unavailable: the network requires a newer version of NONOS",
        5 => "Tor is unavailable: no guard relay could be reached",
        6 => "Tor is unavailable: its directory has expired and no newer one could be fetched",
        7 => "Tor is unavailable: no path through its relays can be drawn",
        _ => "Tor is unavailable, for a reason this fetcher does not know",
    }
}

/* the port of net.anon, 0 while it has not registered. */
fn anon_port() -> u32 {
    let (mut port, mut pid) = (0u32, 0u32);
    let name = b"net.anon";
    let rc = nonos_libc::slice::service::service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || pid == 0 {
        0
    } else {
        port
    }
}

/* How far net.anon has got, and whether it answered the ask at all. */
fn ask(port: u32) -> (Option<Heard>, bool) {
    let (tx, mut rx) = ([STATUS_ASK], [0u8; 16]);
    let n = mk_ipc_call_timeout(port as u64, tx.as_ptr(), 1, rx.as_mut_ptr(), rx.len(), 2_000);
    match usize::try_from(n) {
        Ok(n) if n > 0 => (read(&rx[..n.min(rx.len())]), true),
        _ => (None, false),
    }
}
