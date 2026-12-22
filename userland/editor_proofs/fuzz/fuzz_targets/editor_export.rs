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
//! Any bytes opened as a document and written out each way the editor
//! exports: nothing panics, the Markdown is text, the DOCX is a zip whose
//! end record closes it, and the PDF opens with its header and ends with
//! its end-of-file mark.

#![no_main]

use editor_proofs::doc::export::{docx::to_docx, md::to_markdown, pdf::to_pdf};
use editor_proofs::doc::measure::FixedMeasurer;
use editor_proofs::doc::page::PageMetrics;
use editor_proofs::doc::text_bridge::doc_from_text;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let doc = doc_from_text(&data[..data.len().min(4096)]);
    let _ = to_markdown(&doc);
    let zip = to_docx(&doc);
    assert!(zip.starts_with(b"PK\x03\x04"), "a zip's first entry");
    let end = zip.len().checked_sub(22).expect("room for the end record");
    assert_eq!(&zip[end..end + 4], b"PK\x05\x06", "the end record closes it");
    let pm = PageMetrics { width: 612.0, height: 792.0, margin: 54.0 };
    let pdf = to_pdf(&doc, &pm, &FixedMeasurer);
    assert!(pdf.starts_with(b"%PDF-"), "the header");
    assert!(pdf.trim_ascii_end().ends_with(b"%%EOF"), "the end-of-file mark");
});
