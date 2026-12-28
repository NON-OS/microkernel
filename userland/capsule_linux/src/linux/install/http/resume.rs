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

//! A pinned content tar fetched whole when a stream breaks partway. One
//! GET brings what it can; a reply that stops short is asked again on a
//! fresh stream of the same route from the byte held (`Range: bytes=N-`),
//! and a 206 from there is added to it (part.rs). A mirror that ignores the
//! Range and answers 200 starts it over. An ask after the first that
//! brings no byte ends it; the caller holds the whole to the pin. Each ask
//! goes as get.rs sends a GET: over the route, and only in a development
//! build (`dev-mirror`) to a mirror on the local network dialled directly.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::super::http_reply::complete;
#[cfg(feature = "dev-mirror")]
use super::direct::direct;
use super::get::{request, said, MAX_BODY};
use super::resume_loop::whole_by;
use super::route::exchange;
#[cfg(feature = "dev-mirror")]
use crate::linux::net::route::is_local;
use nonos_user_agent::TOOL;

/// The whole of `path` at `at`, with `host` as the Host line, or None.
pub fn whole(at: &str, port: u16, host: &str, path: &str) -> Option<Vec<u8>> {
    let done = whole_by(
        MAX_BODY,
        |from| {
            if from > 0 {
                resumed(at, from);
            }
            send(at, port, ranged(path, host, from).as_bytes())
        },
        |reply| super::gone::answered(path, reply),
    );
    said(at, path, done.as_deref());
    done
}

/// One ask of `at` and its reply, whole or as far as it came.
fn send(at: &str, port: u16, req: &[u8]) -> Option<Vec<u8>> {
    #[cfg(feature = "dev-mirror")]
    if is_local(at) {
        return direct(at, port, req);
    }
    exchange(at, port, req, MAX_BODY, &complete)
}

/// The GET for `path` from byte `from`; from 0 it is the plain one.
fn ranged(path: &str, host: &str, from: usize) -> String {
    match from {
        0 => request(path, host),
        _ => format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {TOOL}\r\nRange: bytes={from}-\r\n\r\n"),
    }
}

fn resumed(at: &str, have: usize) {
    let line = format!("[LINUX] mirror {at}: stopped at {have} bytes, asking on\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}
