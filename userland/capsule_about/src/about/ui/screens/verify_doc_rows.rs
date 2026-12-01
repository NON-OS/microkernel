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

//! The three claims the document settles on its own.
//!
//! The challenge echo is the anti-replay check and the only part of the document
//! this capsule can verify without the key; the completeness flag is the machine
//! saying whether it still knows everything it is running; the DMA row says
//! whether device DMA is held by the IOMMU, which needs the unit enforcing and
//! no mapping going around it, not the first alone. Its evidence names the unit
//! the kernel reported, so "no IOMMU" reads differently from one bypassed.

use nonos_app_skeleton::PaintBuffer;

use crate::about::data::dma_words::words;
use crate::about::data::doc_parse::Doc;
use crate::about::data::verify::Verdict;
use crate::about::log_words::log_words;

use super::super::kv::row_h;
use super::super::metrics::metrics;
use super::verify_dma_evidence::dma_evidence;
use super::verify_row::row;

pub(super) fn rows(fb: &mut PaintBuffer, rows_y: i32, inner: u32, doc: &Doc) {
    let (m, rh) = (metrics(), row_h());
    let mut log = [0u8; 40];
    let log_n = log_words(doc.log_len, &mut log);
    row(
        fb,
        m.card_pad,
        rows_y,
        inner,
        Verdict::from_bool(doc.challenge_echoed),
        b"challenge came back unchanged",
        b"",
    );
    row(
        fb,
        m.card_pad,
        rows_y + rh as i32,
        inner,
        Verdict::from_bool(doc.registry_complete),
        b"machine recorded everything it runs",
        &log[..log_n],
    );
    let mut ev = [0u8; 40];
    let n = dma_evidence(&mut ev, doc);
    row(
        fb,
        m.card_pad,
        rows_y + (rh * 2) as i32,
        inner,
        Verdict::from_bool(doc.dma_held()),
        words(doc.dma_held()),
        &ev[..n],
    );
}
