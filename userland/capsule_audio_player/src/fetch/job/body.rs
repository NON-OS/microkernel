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

//! The body of a connection: read to its end, unchunked when the server sends
//! it in chunks, written to the part file within the limits, and its
//! first bytes checked as audio.

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::VfsWriter;
use nonos_download::{audio_start, Audio, Chunked, MAX_BYTES};
use nonos_libc::mk_uptime_ms;
use nonos_tls::stream::Stream;

use super::{ended, Step, IDLE_MS, LEAD};
use crate::fetch::io::RouteIo;
use crate::fetch::said::*;
use crate::fetch::set_done;
use crate::track_limit::MAX_FILE;

/// The body, from the bytes that came with the head to the end of the
/// connection.
pub(super) fn pump(
    tls: &mut Stream,
    io: &mut RouteIo,
    file: &mut VfsWriter,
    lead: &mut Vec<u8>,
    total: Option<u64>,
    mut first: Vec<u8>,
    chunked: bool,
) -> Step {
    let mut chunks = chunked.then(Chunked::new);
    let mut last = mk_uptime_ms();
    loop {
        if crate::fetch::cancelled() {
            return Step::Refuse(CANCELLED);
        }
        let came = if first.is_empty() {
            match tls.read(io) {
                Ok(b) => b,
                Err(_) => return ended(file.written(), total, chunks.as_ref()),
            }
        } else {
            core::mem::take(&mut first)
        };
        if came.is_empty() {
            if tls.is_done() {
                return ended(file.written(), total, chunks.as_ref());
            }
            if mk_uptime_ms() - last > IDLE_MS {
                return if file.written() > 0 { Step::Dropped } else { Step::Refuse(STALLED) };
            }
            continue;
        }
        last = mk_uptime_ms();
        let body = match chunks.as_mut() {
            Some(c) => {
                let mut out = Vec::new();
                if c.feed(&came, &mut out).is_err() {
                    return Step::Refuse(BAD_CHUNKS);
                }
                out
            }
            None => came,
        };
        if let Some(step) = keep(file, lead, &body) {
            return step;
        }
        set_done(file.written());
        if chunks.as_ref().is_some_and(Chunked::done) || total.is_some_and(|t| file.written() >= t)
        {
            return Step::Whole;
        }
    }
}

/// Write `body`, held to the limits, and check the first bytes of the file
/// as soon as there are enough to tell: a web page is refused at its first
/// kilobytes, not after the whole of it has come.
fn keep(file: &mut VfsWriter, lead: &mut Vec<u8>, body: &[u8]) -> Option<Step> {
    let after = file.written() + body.len() as u64;
    if after > MAX_BYTES {
        return Some(Step::Refuse(nonos_download::TOO_LARGE));
    }
    if after > u64::from(MAX_FILE) {
        return Some(Step::Refuse(TOO_LARGE_TO_PLAY));
    }
    if file.append(body).is_err() {
        return Some(Step::Refuse(NO_ROOM));
    }
    if lead.len() < LEAD {
        let room = LEAD - lead.len();
        lead.extend_from_slice(&body[..body.len().min(room)]);
        if let Audio::Not(kind) = audio_start(lead, 0) {
            return Some(Step::Refuse(not_audio(kind)));
        }
    }
    None
}
