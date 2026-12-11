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

//! net.core as these proofs play it, through the responder of the shim, and the
//! world each proof starts from with nothing outstanding.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use nonos_libc::{
    reset_push, revive_all, serial, set_group, set_responder, set_service, take_sent,
};

use super::{doorbell, APP, CORE, NTCP, NUDP, WAITER};
use crate::fresh_table::fresh;
use crate::state;
use crate::watch::serve;
use crate::watch::table::Ready;

/// What net.sockets asked of net.core: magic, op, body.
type Seen = Arc<Mutex<Vec<(u32, u16, Vec<u8>)>>>;

/// net.core as these proofs play it: WATCH answers `level`, UNWATCH is
/// fine, and each ARM answers the next doorbell in `arms` (none: empty),
/// or fails while `arm_fails` is set.
pub(super) struct Core {
    pub(super) seen: Seen,
    pub(super) level: Arc<Mutex<u8>>,
    pub(super) arms: Arc<Mutex<VecDeque<Vec<Ready>>>>,
    pub(super) arm_fails: Arc<Mutex<bool>>,
}

fn frame(magic: u32, op: u16, errno: u16, payload: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; 20 + payload.len()];
    r[0..4].copy_from_slice(&magic.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&op.to_le_bytes());
    r[8..10].copy_from_slice(&errno.to_le_bytes());
    r[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    r[20..].copy_from_slice(payload);
    r
}

/// Everything a proof needs, set up and held: the table emptied, the shim
/// reset, net.core found at CORE, and APP and WAITER one process.
pub(super) struct World {
    _t: MutexGuard<'static, ()>,
    _s: MutexGuard<'static, ()>,
    pub(super) core: Core,
}

pub(super) fn world() -> World {
    let t = fresh();
    let s = serial();
    reset_push();
    revive_all();
    set_service(b"net.tcp", 4476, CORE);
    set_service(b"net.udp", 4472, CORE);
    set_service(b"net.dns", 4490, 41);
    assert!(state::discover());
    set_group(APP, APP);
    set_group(WAITER, APP);
    let core = Core {
        seen: Arc::new(Mutex::new(Vec::new())),
        level: Arc::new(Mutex::new(0)),
        arms: Arc::new(Mutex::new(VecDeque::new())),
        arm_fails: Arc::new(Mutex::new(false)),
    };
    let (seen, level, arms, fails) =
        (core.seen.clone(), core.level.clone(), core.arms.clone(), core.arm_fails.clone());
    set_responder(move |_ep, req| {
        let magic = u32::from_le_bytes([req[0], req[1], req[2], req[3]]);
        let op = u16::from_le_bytes([req[6], req[7]]);
        seen.lock().unwrap().push((magic, op, req[20..].to_vec()));
        match (magic, op) {
            (NTCP, 11) | (NUDP, 7) => frame(magic, op, 0, &[*level.lock().unwrap()]),
            (NTCP, 12) | (NUDP, 8) => frame(magic, op, 0, &[]),
            (NTCP, 13) if *fails.lock().unwrap() => frame(magic, op, 3, &[]),
            (NTCP, 13) => {
                let next = arms.lock().unwrap().pop_front().unwrap_or_default();
                frame(magic, op, 0, &doorbell(0, &next))
            }
            _ => frame(magic, op, 3, &[]),
        }
    });
    // The table of the service lives as long as the process, as the capsule
    // does: whatever an earlier proof left outstanding or owed is ARMed and
    // settled before this one, so each starts with nothing out.
    serve::settle();
    for tid in [APP, WAITER] {
        let mut out = [0u8; 4096];
        let _ = serve::arm(tid, &0u64.to_le_bytes(), &mut out);
    }
    let _ = take_sent();
    World { _t: t, _s: s, core }
}
