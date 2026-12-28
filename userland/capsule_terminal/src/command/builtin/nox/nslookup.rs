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

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use crate::term::state::State;

const SERVICE: &[u8] = b"net.dns";
const HDR_LEN: usize = 20;
const TIMEOUT_MS: u64 = 2000;

#[path = "nslookup_ask.rs"]
mod nslookup_ask;
#[path = "nslookup_gate.rs"]
mod nslookup_gate;
#[path = "nslookup_log.rs"]
mod nslookup_log;
#[path = "nslookup_said.rs"]
mod nslookup_said;
#[path = "nslookup_words.rs"]
mod nslookup_words;

use nslookup_ask::request;
use nslookup_gate::may_ask;
use nslookup_log::Ended;
use nslookup_said::answer_line;

pub fn run(state: &mut State, args: &[&[u8]]) -> bool {
    let Some(&host) = args.first() else {
        state.scrollback.push_error(b"usage: nslookup <host>");
        return false;
    };
    let ended = look_up(state, host);
    let _ = nonos_libc::slice::bytes::debug_line(nslookup_log::line(ended).as_ref());
    ended == Ended::Answered
}

/// The lookup of `host`, its outcome on screen; how it ended.
fn look_up(state: &mut State, host: &[u8]) -> Ended {
    let mut port = 0u32;
    let mut pid = 0u32;
    let rc = service_lookup_into(&SERVICE, Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        state.scrollback.push_error(nslookup_words::NO_LOOKUP);
        return Ended::NoService;
    }
    if let Some(why) = may_ask(state) {
        return why;
    }
    let tx = request(host);
    let mut rx = [0u8; HDR_LEN + 4];
    let n = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    if n < HDR_LEN as i64 {
        state.scrollback.push_error(nslookup_words::failed(None));
        return Ended::NotAnswered;
    }
    let code = u16::from_le_bytes([rx[8], rx[9]]);
    if code != 0 || n < (HDR_LEN + 4) as i64 {
        state.scrollback.push_error(nslookup_words::failed(Some(code)));
        return Ended::Refused(code);
    }
    let line = answer_line(host, &rx);
    state.scrollback.push_line(&line);
    Ended::Answered
}
