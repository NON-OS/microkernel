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

//! The run: wait for nox_settle, read each contract, say the count.

use alloc::format;

use nonos_nox_config::DEVNET;
use nonos_settle_proto::{parse_read_reply, Read, OP_HEALTHCHECK, OP_READ};

use crate::call::call;
use crate::io::{pause, say};
use crate::plan::PROBES;

/// nox_settle starts with the desktop services: up to ten minutes.
const WAIT_TRIES: u32 = 120;
const WAIT_MS: u64 = 5_000;

fn wait_for_settle() -> bool {
    for _ in 0..WAIT_TRIES {
        if call(OP_HEALTHCHECK, &[]).is_ok() {
            return true;
        }
        pause(WAIT_MS);
    }
    false
}

pub(crate) fn run() -> i32 {
    say(&format!("start: chain {DEVNET}, {} contracts", PROBES.len()));
    if !wait_for_settle() {
        say("done: nox_settle did not answer");
        return 2;
    }
    let mut read = 0usize;
    for probe in PROBES.iter() {
        let body = Read { chain_id: DEVNET, view: probe.view, args: probe.words() }.encode();
        let answer = match body {
            Some(b) => call(OP_READ, &b),
            None => Err(nonos_settle_proto::EINVAL),
        };
        match answer.as_deref().map(parse_read_reply) {
            Ok(Some(words)) => {
                read += 1;
                say(&format!(
                    "pin held: {} (view {}, {} words)",
                    probe.name,
                    probe.view,
                    words.len()
                ));
            }
            Ok(None) => {
                say(&format!("refused: {} (view {}): reply not words", probe.name, probe.view))
            }
            Err(s) => say(&format!("refused: {} (view {}): status {s}", probe.name, probe.view)),
        }
    }
    say(&format!("done: {read} of {} read with their pins held", PROBES.len()));
    0
}
