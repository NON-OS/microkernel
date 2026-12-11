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

//! Connecting: the files of the user read, the fleet policy and releases built,
//! fresh randomness, the address of the host, the terminal in raw mode, and then
//! the session.

use super::explain::ended;
use super::report::Report;
use super::{args, files, session, term, urandom};
use crate::{Client, NonosAttester};
use alloc::string::String;
use alloc::vec::Vec;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::Receiver;
use std::time::Duration;

pub(super) fn connect(
    a: &args::Args,
    keys: Receiver<Vec<u8>>,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let super::load::Loaded { cfg, policy, fleet, escalate, addrs } = super::load::load(a)?;
    let (mut seed, mut random) = ([0u8; 32], [0u8; 32]);
    if !urandom(&mut seed) || !urandom(&mut random) {
        return Err("no randomness".into());
    }
    let user = files::user_key(&a.key)?;
    let mut c = Client::new(
        cfg,
        NonosAttester { policy: fleet },
        user,
        nsh_crypto::Secret::take(&mut seed),
        random,
    )
    .map_err(|e| {
        alloc::format!("refused before connecting: {} [{e:?}]", super::explain::refusal(&e))
    })?;
    let mut sock = dial(&addrs)?;
    let _ = sock.set_nodelay(true);
    let raw = term::Raw::enter();
    let window = raw.is_raw().then(term::size).flatten();
    let start = session::Start {
        window,
        size: raw.is_raw().then_some(term::size as super::start::SizeOf),
        escalate,
        handshake: Duration::from_secs(a.handshake),
        close_wait: Duration::from_secs(a.close_wait),
    };
    let mut report = Report::new(out, &policy, a.records.clone());
    let done = session::run(&mut c, &mut sock, &keys, &start, &mut report);
    drop(raw);
    done.map_err(|e| ended(&e))
}

/// The first of `addrs` that answers within ten seconds, tried in order.
fn dial(addrs: &[SocketAddr]) -> Result<TcpStream, String> {
    let mut why = String::from("no address");
    for addr in addrs {
        match TcpStream::connect_timeout(addr, Duration::from_secs(10)) {
            Ok(s) => return Ok(s),
            Err(e) => why = alloc::format!("{addr}: {e}"),
        }
    }
    Err(why)
}
