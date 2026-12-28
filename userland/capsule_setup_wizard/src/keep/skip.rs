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

//! Skipping setup on a boot after one that kept its answers.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::{mk_getpid, mk_idle_ms, mk_uptime_ms, mk_yield, Deadline};
use nonos_policy_proto::setup_record::{is_done, Record, ANSWERS_LEN, ANSWERS_PATH};
use nonos_policy_proto::setup_record::{Next, Store, StoreWait, DONE, DONE_PATH};
use nonos_policy_proto::Field;

use crate::server::say::say;

/// What an earlier boot kept, as setup finds it before it asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The answers and the marker: setup is skipped, with these apps off.
    Done(u8),
    /// Nothing kept, or a vfs that stopped answering: setup asks.
    Ask,
    /// The store had not loaded in LOADING_MS: setup asks, says why on its
    /// first screen, and looks again while that screen is shown.
    Late,
}

/// How the wait for the store ended.
enum Loaded {
    Yes,
    Silent,
    Late,
}

/// Between two asks whether the store has loaded.
const STORE_POLL_MS: u64 = 20;
/// How long to wait for the policy service to take the answers back.
const POLICY_WAIT_MS: u64 = 5_000;

/*
 * What an earlier boot kept, once the store has loaded: Done with the apps
 * turned off when it kept both the answers and the marker (every app on for
 * a record kept before setup asked); Late when the store had not loaded in
 * LOADING_MS.
 */
pub fn already_done() -> Kept {
    match store_loaded() {
        Loaded::Yes => kept_now().map_or(Kept::Ask, Kept::Done),
        Loaded::Silent => Kept::Ask,
        Loaded::Late => Kept::Late,
    }
}

/// A store that was late, asked once more without waiting: None while it
/// still loads, else what it keeps, as `already_done` reads it.
pub fn late_loaded() -> Option<Option<u8>> {
    (vfs::store_settled() == Ok(true)).then(kept_now)
}

/// The apps turned off by the record a loaded store keeps beside its marker.
fn kept_now() -> Option<u8> {
    let pid = mk_getpid();
    // One byte past each, so a longer file fails the exact-length checks
    // rather than being cut to a marker or a record.
    let done = vfs::read_file(pid, DONE_PATH, DONE.len() as u32 + 1).is_ok_and(|raw| is_done(&raw));
    let raw = vfs::read_file(pid, ANSWERS_PATH, ANSWERS_LEN as u32 + 1);
    raw.ok().and_then(|raw| Record::decode(&raw)).filter(|_| done).map(|r| r.apps_off)
}

/// Wait for vfs to load the store, up to LOADING_MS, saying so on serial.
fn store_loaded() -> Loaded {
    let mut wait = StoreWait::default();
    let mut said = false;
    loop {
        let store = Store::of(vfs::store_settled());
        match wait.step(store, u64::try_from(mk_uptime_ms()).ok()) {
            Next::Read => break,
            Next::GiveUp => {
                say(b"[SETUP] the store does not answer; asking again\n");
                return Loaded::Silent;
            }
            Next::Late => {
                say(b"[SETUP] the store has not loaded in time; asking now, and looking again while the first screen is shown\n");
                return Loaded::Late;
            }
            Next::Wait => {}
        }
        if store == Store::Loading && !said {
            say(b"[SETUP] the store is still loading; waiting for it before asking\n");
            said = true;
        }
        /* Asked back to back, vfs never has the quiet moment it stages the
         * store in, and gets one slice a second: the wait slowed the load. */
        let _ = mk_idle_ms(STORE_POLL_MS);
    }
    if said {
        say(b"[SETUP] the store has loaded\n");
    }
    Loaded::Yes
}

/// Wait until the policy service has restored the kept answers, so the
/// desktop setup starts on exit reads them rather than the defaults. It sets
/// Persistent back only when it restores, so that field is the signal.
pub fn wait_for_policy() {
    let until = Deadline::after_ms(POLICY_WAIT_MS);
    while !until.expired() {
        let port = nonos_policy_client::lookup();
        if port.and_then(|p| nonos_policy_client::get_bool(p, Field::Persistent)) == Some(true) {
            return;
        }
        let _ = mk_yield();
    }
    say(b"[SETUP] the policy service did not restore the answers in time\n");
}
