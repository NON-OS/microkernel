// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! The serving loop: the radio brought up once before the first request,
//! then requests answered and the scan ticked between them.

use alloc::vec;

use nonos_libc::{ipc_recv_from, ipc_reply};
use nonos_wifi_core::netif::{wire, MAX_RESPONSE};

use crate::driver::Driver;

use super::control::{self, route, Route, REPLY_MAX};
use super::join_serve::join;
use super::link_serve::link_serve;
use super::radio::Radio;
use super::view::view;

const SERVICE_INBOX: u64 = 0;
/// How long the loop waits for a request while a scan runs or a link is up
/// before it services them again; otherwise it waits for the next request.
const SCAN_TICK_MS: u64 = 50;
/// While the firmware rests before a restart, the loop wakes this often to
/// start it once the rest ends, with no request needed to drive it.
const RESTART_TICK_MS: u64 = 500;

pub fn run(mut driver: Driver) -> ! {
    // The gen3 radio comes up once, before the first request; on an adapter
    // this path does not run it records why, for the status reply.
    let mut radio = Radio::start(&mut driver);
    // Large enough for the largest frame of the net_core; a control request (a join
    // body is at most 99 bytes) is far shorter.
    let mut rx = vec![0u8; wire::HDR_LEN + wire::MAX_FRAME];
    let mut reply = vec![0u8; REPLY_MAX];
    let mut link = vec![0u8; MAX_RESPONSE];
    loop {
        let mut sender_pid = 0u32;
        let wait = if radio.scanning() || radio.joined() {
            SCAN_TICK_MS
        } else if radio.restarting() {
            RESTART_TICK_MS
        } else {
            0
        };
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait, &mut sender_pid, None);
        // A receive that failed at once sleeps in recv_ready, so the radio
        // tick keeps its pace even if the inbox is gone.
        let ready = nonos_libc::recv_ready(n);
        radio.tick();
        if !ready || sender_pid == 0 {
            continue;
        }
        let n = n as usize;
        match route(&rx[..n], radio.can_join()) {
            Route::Link => {
                if let Some(len) = link_serve(&mut radio, sender_pid, &rx[..n], &mut link) {
                    let _ = ipc_reply(sender_pid, &link[..len]);
                }
                continue;
            }
            Route::Join(op) => {
                if let Some(len) = join(&mut radio, &driver, op, &mut rx[..n], &mut reply) {
                    let _ = ipc_reply(sender_pid, &reply[..len]);
                }
                continue;
            }
            Route::Control => {
                if let Some(len) = control::answer(&rx[..n], &view(&radio), &mut reply) {
                    let _ = ipc_reply(sender_pid, &reply[..len]);
                }
            }
            // Nothing in the tree speaks anything else to this driver.
            Route::Other => {}
        }
    }
}
