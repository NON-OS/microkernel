// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Enter on an app built here that is not vouched for yet asks the desktop
//! shell to raise the prompt that trusts its developer key. The shell
//! answers at once and the prompt waits on the person; once trusted, the
//! release is read again on the recheck ticks and Enter starts it.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use super::asked::Asked;
use super::fill_step::now_ms;
use super::market::next_id;
use super::state::State;
use super::trust_ask::{answer, await_trust, body_of, request, wants, REPLY_LEN, SHELL};
use super::trust_said::Trust;

const TIMEOUT_MS: u64 = 1_000;

impl State {
    /// What Enter does for a listing whose developer key is not trusted
    /// yet, or None when the selection is not one.
    pub fn ask_trust(&mut self) -> Option<Asked> {
        let l = self.current().filter(|l| wants(l))?;
        let trust = body_of(l).map_or(Trust::Unsendable, |body| call(&body));
        if trust == Trust::Said(0) {
            if let Some(l) = self.current_mut() {
                await_trust(&mut l.known, now_ms());
            }
        }
        Some(Asked::Trust(trust))
    }
}

fn call(body: &[u8]) -> Trust {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SHELL, Some(&mut port), Some(&mut pid));
    if rc < 0 || pid == 0 || port == 0 {
        return Trust::Silent;
    }
    let id = next_id();
    let Some(tx) = request(id, body) else { return Trust::Unsendable };
    let mut rx = [0u8; REPLY_LEN];
    let n = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    let got = usize::try_from(n).ok().and_then(|n| rx.get(..n));
    got.and_then(|rx| answer(rx, id)).map_or(Trust::Silent, Trust::Said)
}
