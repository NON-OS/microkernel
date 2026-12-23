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

//! The big figure of a home: the words above it, the amount and its unit,
//! how it was read, in words, and one line under it. A figure not read
//! says so instead of a number, and one the nodes disagree on says that.

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::look::ink::{AMBER, DIM, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, text, wrapped};
use crate::wallet::state::agree::{words, Seen};

pub struct Figure<'a> {
    pub over: &'a str,
    pub value: Option<&'a str>,
    pub unit: &'a str,
    pub seen: Seen,
    /// What holds of the figure once it is read.
    pub sub: &'a str,
}

/// The figure from `y`, `w` wide; the y under it.
pub fn figure(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, f: &Figure) -> u32 {
    plain(fb, x, y, Kind::Over, f.over);
    let mut y = y + line(Kind::Over) + px(8);
    match (f.seen, f.value) {
        (Seen::Split, _) => {
            text(fb, x, y, Kind::Title, "Two nodes disagree", AMBER);
            y += line(Kind::Title) + px(10);
        }
        (Seen::NotRead, _) | (_, None) => {
            text(fb, x, y, Kind::Title, "Not read yet", TEXT);
            y += line(Kind::Title) + px(10);
        }
        (_, Some(v)) => {
            let end = plain(fb, x, y, Kind::Big, v);
            plain(fb, end + px(14), y, Kind::Unit, f.unit);
            y += line(Kind::Big) + px(4);
        }
    }
    let ink = if f.seen == Seen::Split { AMBER } else { DIM };
    y += wrapped(fb, x, y, w, Kind::Hint, words(f.seen), ink);
    if f.value.is_some() && matches!(f.seen, Seen::OneNode | Seen::Agreed) {
        y += px(6);
        y += wrapped(fb, x, y, w, Kind::Sub, f.sub, crate::wallet::look::ink::SUB);
    }
    y
}
