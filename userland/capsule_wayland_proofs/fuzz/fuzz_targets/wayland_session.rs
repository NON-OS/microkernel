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

//! Any bytes as one Wayland client's session against the shipped server:
//! every global bound at the version offered, then steps read from the input,
//! each a request to an object the client holds or never made, raw wire bytes
//! with any header, a shm descriptor, or input from the desktop. The server
//! must never panic, must answer with whole events, and must keep what it
//! holds bounded; the client's end is closed last, as the capsule's close does.
//! Each input starts from a fresh desktop and host world, on a clock that
//! moves 17 ms a step, and leaves no pool mapped, so a run is the same
//! however many came before it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_wayland_proofs::client::{Client, A};
use nonos_capsule_wayland_proofs::input;
use nonos_capsule_wayland_proofs::linux::{call, guest};

#[path = "wayland_session_words.rs"]
mod words;
use words::{arg, bind_all, Bytes};

/// The most steps one input drives.
const STEPS: usize = 256;
/// The largest descriptor a step passes.
const MAX_FD: usize = 256 * 256 * 4;

/// A memfd of `len` bytes, owned by the session once sent.
fn memfd(len: usize) -> Option<i32> {
    // SAFETY: a fresh memfd, sized before it is handed to the session.
    unsafe {
        let fd = libc::memfd_create(c"fuzz".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return None;
        }
        if libc::ftruncate(fd, len as libc::off_t) != 0 {
            libc::close(fd);
            return None;
        }
        Some(fd)
    }
}

fn step(c: &mut Client, b: &mut Bytes, ids: &mut Vec<u32>, fresh: &mut u32) {
    if c.s.guest.display.room() < 4096 {
        c.events();
    }
    match b.byte() % 10 {
        0 => input::tap(u32::from(b.byte() % 128), u16::from(b.byte() % 16)),
        1 => input::motion(i32::from(b.byte()) * 4 - 50, i32::from(b.byte()) * 3 - 50),
        2 => input::click(
            1 + u32::from(b.byte() % 3),
            (i32::from(b.byte()) * 4, i32::from(b.byte()) * 3),
        ),
        3 => input::wheel(i32::from(b.byte() as i8), i32::from(b.byte() as i8), (100, 100)),
        4 => {
            let n = usize::from(b.byte()).min(c.s.guest.display.room());
            let raw = b.take(n).to_vec();
            c.s.send(&raw, &[]);
        }
        _ => {
            let object = match b.byte() % 8 {
                0 => u32::from(b.byte()),
                _ => ids[b.byte() as usize % ids.len()],
            };
            let opcode = u16::from(b.byte() % 16);
            let args: Vec<A> = (0..b.byte() % 8).map(|_| arg(b, ids, fresh)).collect();
            let fds: Vec<i32> = match b.byte() % 8 {
                0 => memfd(usize::from(u16::from_le_bytes([b.byte(), b.byte()])) * 4 % MAX_FD)
                    .into_iter()
                    .collect(),
                _ => Vec::new(),
            };
            c.req_fds(object, opcode, &args, &fds);
        }
    }
    if b.byte() % 3 == 0 {
        c.events();
    }
    let _ = c.s.tick();
    let s = &c.s.guest.scene;
    assert!(s.surfaces.len() <= 4096 && s.buffers.len() <= 4096 && s.pools.len() <= 4096);
    assert!(s.subs.restack.len() <= 256 && s.on_output.len() <= 4096);
}

fuzz_target!(|data: &[u8]| {
    nonos_app_skeleton::desk::with(|d| *d = Default::default());
    nonos_libc::world::with(|w| *w = Default::default());
    call::set_clock(1);
    let mut b = Bytes(data);
    let mut c = Client::new();
    let mut ids = bind_all(&mut c);
    let mut fresh = 100u32;
    for i in 0..STEPS as u64 {
        if b.0.is_empty() || c.s.guest.objects.failed() {
            break;
        }
        call::set_clock(1 + i * 17);
        step(&mut c, &mut b, &mut ids, &mut fresh);
    }
    c.events();
    c.s.disconnect();
    drop(c);
    guest::unmap_all();
});
