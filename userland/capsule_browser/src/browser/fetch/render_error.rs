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

use alloc::vec::Vec;

use crate::browser::html::flow::{Flow, Style};

/*
 * The reason is its own paragraph under a short heading: a certificate or
 * TLS reason is a whole sentence, and as a heading it wrapped over half the
 * page in bold.
 */
pub fn render_error(msg: &str, width: u32) -> crate::browser::layout::doc::RenderDocument {
    render_page("Could not load this page", &[alloc::string::String::from(msg)], width)
}

/// A page of the browser's own: `heading`, then each of `paragraphs` as a
/// paragraph of its own, laid out at `width`.
pub fn render_page(
    heading: &str,
    paragraphs: &[alloc::string::String],
    width: u32,
) -> crate::browser::layout::doc::RenderDocument {
    let mut flows = Vec::from([Flow::Text(
        alloc::string::String::from(heading),
        Style { heading: 2, bold: true, pre: false, color: 0, bg: 0 },
    )]);
    for p in paragraphs {
        flows.push(Flow::Break);
        flows.push(Flow::Text(p.clone(), Style::default()));
    }
    crate::browser::layout::build(&flows, width, nonos_app_skeleton::font_advance())
}
