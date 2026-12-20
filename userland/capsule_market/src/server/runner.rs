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

use alloc::vec;

use nonos_libc::ipc_recv_from;

use crate::bonds::Bonds;
use crate::clock::now_ms;
use crate::follow::Follower;
use crate::protocol::{decode_request, E_INVAL, E_MSGSIZE, HDR_LEN, RX_BUF_LEN, TX_BUF_LEN};
use crate::protocol::{OP_GET_APP, OP_GET_COMMERCE, OP_GET_LINUX_POLICY, OP_GET_RELEASE};
use crate::protocol::{OP_GET_LOGO, OP_HEALTHCHECK, OP_INSTALL_READY, OP_LIST_APPS, OP_LOAD_INDEX};
use crate::protocol::{OP_GET_REBUILT, OP_SHARE_REVIEWS, OP_UNTRUST_LOCAL, OP_WRITE_REVIEW};
use crate::protocol::{OP_GET_REVIEWS, OP_PUBLISH_LOCAL, OP_PUT_REVIEW, OP_TRUST_LOCAL};
use crate::reviews::Reviews;
use crate::server::error::{reply_decode_failed, reply_status};
use crate::server::handlers;
use crate::store::Store;
use crate::verify::Verifier;

pub fn run<V: Verifier>(store: &mut Store, verifier: &V, mut restored: bool) -> ! {
    let mut rx = vec![0u8; RX_BUF_LEN];
    let mut tx = vec![0u8; TX_BUF_LEN];
    let mut bonds = Bonds::default();
    let mut reviews = Reviews::default();
    let mut follow = Follower::default();
    loop {
        let mut sender = 0u32;
        let wait = bonds.wait_ms().max(follow.wait_ms());
        let n = ipc_recv_from(0, &mut rx, wait, &mut sender, None);
        bonds.tick(now_ms());
        follow.tick(store, &mut bonds.work, now_ms());
        bonds.pump(now_ms());
        // Settle answers to the follow plan and the bond reads are taken here
        // and need no reply.
        /* A count past the buffer is not trusted: the frame is dropped. */
        let Some(frame) = usize::try_from(n).ok().and_then(|n| rx.get(..n)) else {
            continue;
        };
        if frame.is_empty()
            || follow.on_frame((sender, frame), store, verifier, now_ms())
            || bonds.on_frame(sender, frame, now_ms())
        {
            continue;
        }
        let Some(req) = decode_request(frame) else {
            reply_decode_failed(&mut tx, E_INVAL);
            continue;
        };
        let body = usize::try_from(req.payload_len)
            .ok()
            .and_then(|len| HDR_LEN.checked_add(len))
            .and_then(|end| frame.get(HDR_LEN..end));
        let Some(body) = body else {
            reply_status(&mut tx, &req, E_MSGSIZE);
            continue;
        };
        restored = restored || crate::local_keep::restore(store, verifier);
        reviews.restore();
        match req.op {
            OP_HEALTHCHECK => handlers::health::handle(&req, &mut tx),
            OP_LOAD_INDEX => handlers::load_index::handle(store, verifier, body, &req, &mut tx),
            OP_LIST_APPS => {
                handlers::list_apps::handle(store, &mut bonds.work, &req, &mut tx);
                bonds.pump(now_ms());
            }
            OP_GET_APP => handlers::get_app::handle(store, body, &req, &mut tx),
            OP_GET_RELEASE => handlers::get_release::handle(store, body, &req, &mut tx),
            OP_INSTALL_READY => {
                handlers::install_ready::handle(store, &mut bonds, body, &req, &mut tx);
                // After the answer is sent, so no caller waits on the meter.
                crate::work::ask_owned(&mut bonds.work, now_ms() / 1000);
                bonds.pump(now_ms());
            }
            OP_GET_REBUILT => {
                handlers::get_rebuilt::handle(store, &mut bonds, body, &req, &mut tx);
                bonds.pump(now_ms());
            }
            OP_GET_COMMERCE => handlers::get_commerce::handle(store, body, &req, &mut tx),
            OP_GET_LINUX_POLICY => handlers::get_linux_policy::handle(store, body, &req, &mut tx),
            OP_GET_LOGO => handlers::get_logo::handle(store, body, &req, &mut tx),
            OP_PUBLISH_LOCAL => {
                handlers::publish_local::handle(store, verifier, body, &req, &mut tx)
            }
            OP_TRUST_LOCAL => handlers::trust_local::handle(store, sender, body, &req, &mut tx),
            OP_UNTRUST_LOCAL => handlers::untrust_local::handle(store, sender, body, &req, &mut tx),
            OP_PUT_REVIEW => {
                handlers::put_review::handle(store, &mut reviews, sender, body, &req, &mut tx)
            }
            OP_GET_REVIEWS => handlers::get_reviews::handle(&reviews, body, &req, &mut tx),
            OP_SHARE_REVIEWS => {
                handlers::share_reviews::handle(&reviews, sender, body, &req, &mut tx)
            }
            OP_WRITE_REVIEW => {
                handlers::write_review::handle(store, &mut reviews, sender, body, &req, &mut tx)
            }
            _ => reply_status(&mut tx, &req, E_INVAL),
        }
    }
}
