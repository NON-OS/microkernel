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

//! A setting changed just before Power Off: the shell asks the store to keep
//! now (OP_KEEP) before the disks settle, so the change is on the disk
//! without the wait for changes to go quiet that the keeper loop takes.

use std::sync::{Mutex, MutexGuard};

use nonos_libc::{set_uptime_ms, take_replies, take_said, SETTER_PID};
use nonos_policy_proto::{Field, Header, E_NOT_READY, E_OK, HDR_LEN, OP_KEEP};
use policy_proofs::keep::{now, on_disk, tick, wipe_disk};
use policy_proofs::restore::{put_back, set_settled};
use policy_proofs::server::serve::serve;
use policy_proofs::store::{defaults, get_u8, set_bool, set_u8, state::STORE};

const STRANGER_PID: u32 = 77;

fn boot() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    let held = ONE.lock().unwrap_or_else(|e| e.into_inner());
    restart();
    held
}

fn restart() {
    *STORE.lock() = defaults::store();
    set_settled(true);
    wipe_disk();
    let _ = take_said();
}

/// A theme other than the one the store holds, set by Settings.
fn change_theme() -> u8 {
    let was = get_u8::get(Field::Theme).expect("a theme");
    let to = if was == 0 { 1 } else { 0 };
    assert!(set_u8::set(Field::Theme, to));
    to
}

/// OP_KEEP from `sender`, through `serve`: the status of the reply.
fn ask_keep(sender: u32) -> u16 {
    let mut f = [0u8; HDR_LEN];
    Header { op: OP_KEEP, field: 0, kind: 0, status: 0, payload_len: 0 }.encode(&mut f);
    let _ = take_replies();
    serve(sender, &f);
    let replies = take_replies();
    assert_eq!(replies.len(), 1, "one answer");
    assert_eq!(replies[0].0, sender);
    let hdr = Header::decode(&replies[0].1).expect("a whole header");
    assert_eq!((hdr.op, hdr.payload_len), (OP_KEEP, 0));
    hdr.status
}

#[test]
fn a_change_just_before_power_off_is_on_the_disk_when_power_off_asks() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, true));
    set_uptime_ms(50_000);
    tick();
    let theme = change_theme();
    set_uptime_ms(50_100);
    tick();
    set_uptime_ms(50_200);
    tick();
    assert_eq!(on_disk(), None, "the keeper waits for the change to go quiet");
    assert_eq!(ask_keep(SETTER_PID), E_OK);
    let disk = on_disk().expect("kept now");
    restart();
    put_back(&disk);
    assert_eq!(get_u8::get(Field::Theme), Some(theme), "the change comes back at the next start");
}

#[test]
fn asking_again_writes_nothing_new_and_any_caller_may_ask() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, true));
    change_theme();
    assert_eq!(ask_keep(STRANGER_PID), E_OK);
    assert!(on_disk().is_some());
    wipe_disk();
    assert_eq!(ask_keep(STRANGER_PID), E_OK, "the disk holds every change");
    assert_eq!(on_disk(), None, "so nothing is written");
    set_uptime_ms(90_000);
    tick();
    assert_eq!(on_disk(), None, "nor by the keeper after it");
}

#[test]
fn a_second_change_is_written_at_once_without_the_quiet_wait() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, true));
    change_theme();
    assert!(now());
    wipe_disk();
    change_theme();
    assert!(now(), "a second change, at once");
    assert!(on_disk().is_some());
}

#[test]
fn before_the_restore_is_done_it_keeps_nothing_and_says_so() {
    let _boot = boot();
    set_settled(false);
    assert!(set_bool::set(Field::Persistent, true));
    change_theme();
    assert_eq!(ask_keep(SETTER_PID), E_NOT_READY);
    assert_eq!(on_disk(), None, "the defaults would replace what an earlier boot kept");
}

#[test]
fn a_machine_that_keeps_nothing_writes_nothing_and_answers_ok() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, false));
    change_theme();
    assert_eq!(ask_keep(SETTER_PID), E_OK);
    assert_eq!(on_disk(), None);
}
