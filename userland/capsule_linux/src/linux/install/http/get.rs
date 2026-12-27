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

//! A GET to a package mirror, named and reached through the network the
//! person chose (route.rs). Only a development build (`dev-mirror`) dials a
//! mirror on the local network directly by address, as raw.rs says.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::super::http_reply::{body, complete};
use super::super::mirror::mirror;
#[cfg(feature = "dev-mirror")]
use super::direct::direct;
use super::route::exchange;
#[cfg(feature = "dev-mirror")]
use crate::linux::net::route::is_local;
use nonos_user_agent::TOOL;

/// Enough for the largest package index, or a pinned content tar holding a
/// program up to PROGRAM_MAX with its data; a reply beyond it is refused
/// rather than truncated into a half-parsed index.
pub(super) const MAX_BODY: usize = 160 << 20;

/// A GET to the mirror of Alpine.
pub fn get(path: &str) -> Option<Vec<u8>> {
    let (at, port, host) = mirror();
    get_as(at, port, host, path)
}

/// A GET to `at`, a mirror name or a dotted IPv4 address, with `host` as
/// the Host line.
pub fn get_as(at: &str, port: u16, host: &str, path: &str) -> Option<Vec<u8>> {
    let req = request(path, host);
    let t0 = super::super::timing::now();
    #[cfg(feature = "dev-mirror")]
    let raw = match is_local(at) {
        true => direct(at, port, req.as_bytes()),
        false => exchange(at, port, req.as_bytes(), MAX_BODY, &complete),
    };
    #[cfg(not(feature = "dev-mirror"))]
    let raw = exchange(at, port, req.as_bytes(), MAX_BODY, &complete);
    let ms = super::super::timing::now().saturating_sub(t0);
    super::super::timing::got(raw.as_ref().map_or(0, Vec::len), ms);
    super::gone::answered(path, raw.as_deref());
    let got = raw.and_then(body);
    said(at, path, got.as_deref());
    got
}

/// The GET for `path`, with `host` as the Host line, kept open (keep.rs).
pub fn request(path: &str, host: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {TOOL}\r\n\r\n")
}

/// The serial line for what a GET to `at` brought.
pub fn said(at: &str, path: &str, got: Option<&[u8]>) {
    let line = match got {
        Some(b) => format!("[LINUX] mirror {at}: {path}, {} bytes\n", b.len()),
        None => format!("[LINUX] mirror {at}: GET {path} gave no whole 200 reply\n"),
    };
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}
