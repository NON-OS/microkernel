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

//! A fresh guest, before anything has been put in it.

use alloc::vec::Vec;

use super::fd::Fd;
use super::handle::Guest;
use super::layout::{BRK_BASE, MMAP_BASE};

impl Guest {
    pub fn new(pid: u32) -> Self {
        Guest {
            pid,
            brk: BRK_BASE,
            mmap_next: MMAP_BASE,
            fds: Fd::standard(),
            regions: Vec::new(),
            pages: Default::default(),
            memfd_spans: Vec::new(),
            pipes: Vec::new(),
            pipe_ends: Vec::new(),
            event_used: Vec::new(),
            timer_used: Vec::new(),
            events: Vec::new(),
            timers: Vec::new(),
            children: Vec::new(),
            threads: Vec::new(),
            clear_tids: Vec::new(),
            waits: Vec::new(),
            futex_until: Vec::new(),
            futex_bits: Vec::new(),
            signals: super::sigqueue::Signals::default(),
            display: Default::default(),
            objects: Default::default(),
            scene: Default::default(),
            cwd: alloc::vec![b'/'],
            automap: Vec::new(),
            fs_base: 0,
            exited: None,
            /*
             * The personality hosts it, and a fresh guest leads its own group
             * and session until something says otherwise.
             */
            parent: nonos_libc::mk_getpid(),
            pgid: pid,
            sid: pid,
            umask: crate::linux::call::DEFAULT_UMASK,
            forked: Vec::new(),
            tasks: 0,
            pidfd_found: crate::linux::call::pidfd::Found::Nowhere,
            ended: Vec::new(),
            sleepers: Vec::new(),
            blocked: Vec::new(),
            links: Default::default(),
            app: crate::linux::app::AppIdentity::NOTHING,
            sockets: crate::linux::net::sock::Holder::new(pid),
        }
    }
}
