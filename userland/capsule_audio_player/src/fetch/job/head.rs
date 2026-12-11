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

//! One connection up to its body: the route, TLS with the chain checked
//! for the host, the request from the byte the file has reached, and the
//! response head read and judged.

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::VfsWriter;
use nonos_download::{decide, parse_head, request, Decision, DlUrl};
use nonos_libc::mk_uptime_ms;
use nonos_route_link::{Route, RouteStream};
use nonos_tls::stream::{connect, Stream};
use nonos_tls::{rtc_now, SessionError};

use super::body::pump;
use super::{Step, HEAD_MAX, IDLE_MS};
use crate::fetch::io::RouteIo;
use crate::fetch::said::*;
use crate::fetch::{set_stage, set_total, Stage};
use crate::track_limit::MAX_FILE;

/// One connection: from the byte the file has reached.
pub(super) fn fetch(
    route: Route,
    url: &DlUrl,
    file: &mut VfsWriter,
    lead: &mut Vec<u8>,
    total: &mut Option<u64>,
    redirects: u8,
) -> Step {
    set_stage(Stage::Connecting);
    let Ok(stream) = RouteStream::connect(route, &url.host, url.port) else {
        return if file.written() > 0 { Step::Dropped } else { Step::Refuse(NO_CONNECTION) };
    };
    let mut io = RouteIo(stream);
    set_stage(Stage::Securing);
    let mut tls = match connect(&mut io, url.host.as_bytes(), rtc_now()) {
        Ok(tls) => tls,
        Err(SessionError::Certificate) => return Step::Refuse(BAD_CERT),
        Err(_) if file.written() > 0 => return Step::Dropped,
        Err(_) => return Step::Refuse(TLS_FAILED),
    };
    let from = file.written();
    if tls.write_all(&mut io, request(url, from).as_bytes()).is_err() {
        return Step::Dropped;
    }
    let (raw, first) = match read_head(&mut tls, &mut io) {
        Ok(h) => h,
        Err(step) => return step,
    };
    let Some(head) = parse_head(&raw) else { return Step::Refuse(NOT_HTTP) };
    let (at, length, chunked) = match decide(&head, url, from, redirects) {
        Decision::Redirect(next) => return Step::Redirect(next),
        Decision::Refuse(why) => return Step::Refuse(why),
        Decision::Body { at, total, chunked } => (at, total, chunked),
    };
    if at == 0 && from > 0 {
        if file.restart().is_err() {
            return Step::Refuse(NO_ROOM);
        }
        lead.clear();
    }
    if length.is_some_and(|n| n > u64::from(MAX_FILE)) {
        return Step::Refuse(TOO_LARGE_TO_PLAY);
    }
    if length.is_some() {
        *total = length;
    }
    set_total(*total);
    if total.is_some_and(|t| file.written() >= t) {
        return Step::Whole;
    }
    set_stage(Stage::Downloading);
    pump(&mut tls, &mut io, file, lead, *total, first, chunked)
}

/// The response head, and any body bytes that came with it.
fn read_head(tls: &mut Stream, io: &mut RouteIo) -> Result<(Vec<u8>, Vec<u8>), Step> {
    let mut got = Vec::new();
    let since = mk_uptime_ms();
    loop {
        if let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = got.split_off(end + 4);
            return Ok((got, rest));
        }
        if got.len() > HEAD_MAX {
            return Err(Step::Refuse(NOT_HTTP));
        }
        if crate::fetch::cancelled() {
            return Err(Step::Refuse(CANCELLED));
        }
        let more = tls.read(io).map_err(|_| Step::Dropped)?;
        if more.is_empty() {
            if tls.is_done() || mk_uptime_ms() - since > IDLE_MS {
                return Err(Step::Dropped);
            }
            continue;
        }
        got.extend_from_slice(&more);
    }
}
