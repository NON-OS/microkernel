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

//! Whether a response the connection cut was a download, and how much of
//! it came: its head arrived, its status is a success and its type is
//! not one the page renders.

use super::head::{scan, Framing, Scan};
use super::parse::content_kind;
use super::types::ContentKind;

/// The body bytes that came of the download at the head of `raw`, and the
/// length its server declared, or None when `raw` is not a download.
pub fn download_of(raw: &[u8]) -> Option<(usize, Option<u64>)> {
    let Scan::Head(h) = scan(raw) else { return None };
    if h.status / 100 != 2 || matches!(content_kind(&h.mime), ContentKind::Html | ContentKind::Text)
    {
        return None;
    }
    let declared = match h.framing {
        Framing::Length(n) => Some(n),
        _ => None,
    };
    Some((raw.len() - h.body_at, declared))
}
