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
//! A listing price, and for a paid one the payee it pays, as the market
//! commerce block says them.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::bytes::as_str;
use super::metrics::metrics;
use crate::store::market::Kec;
use crate::store::payee::payee_line;
use crate::store::price::{gas_line, price_line, Price};

/// The step of a line, in logical pixels.
const LINE: u32 = 20;

/// Paints and returns the y to carry on from. The payee, an address in
/// full, is cut inside a word where it is wider than the pane, so every
/// byte of it is on some line.
pub fn paint(fb: &mut PaintBuffer, p: &Price, left: u32, room: u32, mut top: i32) -> i32 {
    let (px, ink, step) = (metrics().small_px, roles().accent, scale().px(LINE) as i32);
    let price = price_line(p);
    let payee = payee_line(&Kec, p).unwrap_or_else(Vec::new);
    let payee = as_str(&payee);
    let mut said: Vec<&str> = alloc::vec![as_str(&price)];
    said.extend(gas_line(p).map(as_str));
    said.extend(text::wrap_hard(payee, room, px).into_iter().map(|(a, b)| &payee[a..b]));
    for line in said {
        text::left(fb, left, top, line, ink, px);
        top += step;
    }
    top
}
