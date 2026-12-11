// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Enter on an app built here that is not vouched for yet asks the desktop
//! shell to raise the prompt that trusts its developer key. The shell
//! answers at once and the prompt waits on the person; once trusted, the
//! release is read again on the recheck ticks and Enter starts it.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use alloc::vec::Vec;

use super::asked::Asked;
use super::fill_step::now_ms;
use super::market::next_id;
use super::state::State;
use super::trust_ask::{answer, await_trust, body_of, request, revokes, wants};
use super::trust_ask::{OP_ASK_TRUST_KEY, OP_ASK_UNTRUST_KEY};
use super::trust_ask::{REPLY_LEN, SHELL};
use super::trust_said::Trust;

const TIMEOUT_MS: u64 = 1_000;

impl State {
    /// What Enter does for a listing whose developer key is not trusted
    /// yet, or None when the selection is not one.
    pub fn ask_trust(&mut self) -> Option<Asked> {
        self.current().filter(|l| wants(l))?;
        Some(Asked::Trust(self.ask_key(false)))
    }

    /// What `t` does: ask the person to stop trusting the developer key of
    /// a listing vouched for, to rotate the key or because it was lost.
    pub fn ask_untrust(&mut self) -> Asked {
        match self.current().is_some_and(revokes) {
            true => Asked::Untrust(self.ask_key(true)),
            false => Asked::NoTrustedKey,
        }
    }

    fn ask_key(&mut self, revoke: bool) -> Trust {
        let op = if revoke { OP_ASK_UNTRUST_KEY } else { OP_ASK_TRUST_KEY };
        let ask = |body: Vec<u8>| ask_shell(op, &body).map_or(Trust::Silent, Trust::Said);
        let trust = self.current().and_then(body_of).map_or(Trust::Unsendable, ask);
        if trust == Trust::Said(0) {
            if let Some(l) = self.current_mut() {
                await_trust(&mut l.known, revoke, now_ms());
            }
        }
        trust
    }
}

/// Ask the shell, which answers each ask with a status; None when no
/// shell holds its service or it did not answer in time.
pub(super) fn ask_shell(op: u16, body: &[u8]) -> Option<i32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SHELL, Some(&mut port), Some(&mut pid));
    if rc < 0 || pid == 0 || port == 0 {
        return None;
    }
    let id = next_id();
    let tx = request(op, id, body)?;
    let mut rx = [0u8; REPLY_LEN];
    let n = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    let got = usize::try_from(n).ok().and_then(|n| rx.get(..n));
    got.and_then(|rx| answer(rx, op, id))
}
