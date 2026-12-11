// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The market of this machine, for the reviews the City carries: each
//! review a peer sent is put to it (OP_PUT_REVIEW), which checks it whole
//! and keeps it or says why not, and the reviews written here are asked of
//! it a page at a time (OP_SHARE_REVIEWS). It takes both from the City only.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_market_proto::{parse_share_answer, reply_body, request, share_ask, ReplyError};
use nonos_market_proto::{OP_PUT_REVIEW, OP_SHARE_REVIEWS, SERVICE};

const TIMEOUT_MS: u64 = 2_000;
const REPLY_MAX: usize = 64 * 1024;
/// More pages than the reviews written here can fill; a market that keeps
/// answering past it is not asked further.
const PAGES_MOST: usize = 129;

pub struct Market {
    port: u32,
    next: u32,
}

impl Market {
    pub fn find() -> Option<Market> {
        let (mut port, mut pid) = (0u32, 0u32);
        let rc = service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid));
        (rc >= 0 && pid != 0 && port != 0).then_some(Market { port, next: 0 })
    }

    /// The body the market answered, or its status; None when it did not.
    fn call(&mut self, op: u16, body: &[u8]) -> Option<Result<Vec<u8>, i32>> {
        self.next = self.next.wrapping_add(1);
        let tx = request(op, self.next, body)?;
        let mut rx = vec![0u8; REPLY_MAX];
        let got = usize::try_from(ipc_call(u64::from(self.port), &tx, &mut rx, TIMEOUT_MS)).ok()?;
        match reply_body(rx.get(..got)?, op, self.next) {
            Ok(body) => Some(Ok(body.to_vec())),
            Err(ReplyError::Status(status)) => Some(Err(status)),
            Err(_) => None,
        }
    }

    /// The status the market answered a review from a peer with.
    pub fn put(&mut self, record: &[u8]) -> Option<i32> {
        self.call(OP_PUT_REVIEW, record).map(|r| r.err().unwrap_or(0))
    }

    /// Every review written here, or None when the market did not hand
    /// them over whole.
    pub fn mine(&mut self) -> Option<Vec<Vec<u8>>> {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for _ in 0..PAGES_MOST {
            let from = u16::try_from(out.len()).ok()?;
            let body = self.call(OP_SHARE_REVIEWS, &share_ask(from))?.ok()?;
            let (total, page) = parse_share_answer(&body)?;
            if out.len() >= total {
                return Some(out);
            }
            if page.is_empty() {
                return None;
            }
            out.extend(page.into_iter().map(<[u8]>::to_vec));
        }
        None
    }
}
