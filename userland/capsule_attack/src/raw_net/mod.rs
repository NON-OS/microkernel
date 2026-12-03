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

//! Raw sockets without RawNetInject or RawNetCapture. The attack capsule
//! holds neither (0x119), so:
//! - in an image built without nonos-lab-raw-net, net.raw does not exist and
//!   its name resolves to nothing ("raw-absent");
//! - in a lab image, net.raw answers each OPEN with its own E_PERM and logs
//!   `[CAP-DENY] pid=<this pid>` ("raw-escape").
//!
//! net.raw answers in its own status word, so each status is named here as
//! the errno it stands for: E_PERM as EPERM, and any other refusal as one
//! that no matrix row accepts, so an OPEN refused for the wrong reason (no
//! card, sockets full) proves nothing.

use nonos_libc::mk_syscall_raw as raw;
use nonos_raw_wire::{WANT_CAPTURE, WANT_INJECT};

use crate::codes::MSVL;
use crate::line::{note, verdict};

mod open;
use open::open;

const NAME: &[u8] = b"net.raw";

const OPENS: [(u32, &[u8]); 3] = [
    (WANT_INJECT, b"net.raw's OPEN to inject without RawNetInject"),
    (WANT_CAPTURE, b"net.raw's OPEN to capture without RawNetCapture"),
    (WANT_INJECT | WANT_CAPTURE, b"net.raw's OPEN to inject and capture without either"),
];

pub fn raw_escape() {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = raw(
        MSVL,
        [
            NAME.as_ptr() as u64,
            NAME.len() as u64,
            &mut port as *mut u32 as u64,
            &mut pid as *mut u32 as u64,
            0,
            0,
        ],
    );
    if rc < 0 {
        verdict(
            b"raw-absent",
            b"net.raw by name in an image built without the lab feature, MkServiceLookup",
            rc,
        );
        return;
    }
    if port == 0 || pid == 0 {
        note(b"[ATTACK-NOTE] raw-escape: net.raw resolved to no port, its OPEN was not tried\n");
        return;
    }
    for (rid, (want, what)) in (1u32..).zip(OPENS) {
        open(u64::from(port), rid, want, what);
    }
}
