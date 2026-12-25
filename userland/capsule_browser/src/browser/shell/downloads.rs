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

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::dl_name::name_of;
use super::dl_words::{cause, cut_off, TOO_LARGE, UNASKED};
use super::types::{DlState, Download, Downloaded, Kept};
use crate::browser::http::response::download_of;

pub const MAX_DOWNLOADS: usize = 64;
/// The most a download keeps: the most a fetch reads (MAX_BODY in
/// fetch/constants.rs), so a body that came is never refused for its size.
pub const MAX_SAVE: usize = 4 * 1024 * 1024;

/// A tab's mailbox entry for `body`, which is kept only up to `MAX_SAVE`.
pub fn received(url: String, body: Vec<u8>) -> Downloaded {
    let bytes = body.len() as u64;
    let body = if body.len() <= MAX_SAVE { Ok(body) } else { Err(String::from(TOO_LARGE)) };
    Downloaded { url, bytes, body }
}

/// A tab's mailbox entry for a file of `bytes` a script sent the tab to,
/// which the person did not ask for: listed as not saved, nothing kept.
pub fn unasked(url: String, bytes: usize) -> Downloaded {
    Downloaded { url, bytes: bytes as u64, body: Err(String::from(UNASKED)) }
}

/// A tab's mailbox entry for the response `raw` of `url` whose connection
/// closed before it was whole, when it was a download: listed as cut off
/// after what came of it, and nothing of it kept.
pub fn cut(url: String, raw: &[u8]) -> Option<Downloaded> {
    let (got, of) = download_of(raw)?;
    Some(Downloaded { url, bytes: got as u64, body: Err(cut_off(got as u64, of)) })
}

/// Records a download, dropping the oldest past `MAX_DOWNLOADS`.
pub fn push(list: &mut Vec<Download>, url: &str, bytes: u64, at_ms: i64, state: DlState) {
    let name = name_of(url);
    list.push(Download { name, url: String::from(url), bytes, at_ms, state, kept: Kept::ThisBoot });
    let over = list.len().saturating_sub(MAX_DOWNLOADS);
    list.drain(..over);
}

/// Settles the `Saving` record of `url` started at `at_ms`: `Saved` under the
/// name it was written as, or `Failed` with the reason.
pub fn push_saved(
    list: &mut [Download],
    url: &str,
    at_ms: i64,
    saved: Result<(String, Kept), &str>,
) {
    let Some(d) = list.iter_mut().find(|d| d.url == url && d.at_ms == at_ms) else {
        return;
    };
    match saved {
        Ok((name, kept)) => {
            d.state = DlState::Saved;
            d.name = name;
            d.kept = kept;
        }
        Err(why) => d.state = DlState::Failed(cause(why)),
    }
}

/// Records a download that was not saved, for the cause `why` a save or a
/// fetch gave, in the plain words of `dl_words`.
pub fn push_failed(list: &mut Vec<Download>, url: &str, bytes: u64, at_ms: i64, why: &str) {
    push(list, url, bytes, at_ms, DlState::Failed(cause(why)));
}

/// `[all, saved, failed]`; a download still saving counts only under all.
pub fn counts(list: &[Download]) -> [usize; 3] {
    let failed = list.iter().filter(|d| matches!(d.state, DlState::Failed(_))).count();
    let saved = list.iter().filter(|d| d.state == DlState::Saved).count();
    [list.len(), saved, failed]
}

/// Indices of the downloads filter pill `pill` (All, Saved, Failed) lists,
/// newest first.
pub fn filter(list: &[Download], pill: u8) -> Vec<usize> {
    let keep = |d: &Download| match pill {
        1 => d.state == DlState::Saved,
        2 => matches!(d.state, DlState::Failed(_)),
        _ => true,
    };
    (0..list.len()).rev().filter(|&i| keep(&list[i])).collect()
}

/// A size for people: `17 B`, `512 KB`, `3.8 MB`, `1.2 GB` (tenths cut).
pub fn human_bytes(n: u64) -> String {
    const K: u64 = 1024;
    match n {
        0..K => format!("{} B", n),
        K..0x10_0000 => format!("{} KB", n / K),
        0x10_0000..0x4000_0000 => format!("{}.{} MB", n / (K * K), n * 10 / (K * K) % 10),
        _ => format!("{}.{} GB", n / (K * K * K), n / (K * K) * 10 / K % 10),
    }
}
