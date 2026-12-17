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

//! Where a value bound late in a handler is made, and what of the
//! `__init__` that binds it is to go. An `__init__` that holds nothing but
//! the call of the base and the late line is named to go whole, as the
//! other notes on a handler `__init__` name it. 43-url-shortener, told
//! either to delete the late line or the `__init__` whole, wrote the same
//! answer again in attempt four of two runs, and made the value with the
//! server only once the larger coder took over in attempt five.

use super::super::super::closed::indent;

/// The number and code of a line that binds `name` on an object not
/// `self`, as `httpd.kv_store = KVStore()` where the server is made: the
/// late line, on `self`, is never one.
pub fn once<'a>(lines: &[&'a str], name: &str) -> Option<(usize, &'a str)> {
    let field = format!(".{name} = ");
    (lines.iter().enumerate().map(|(k, l)| (k + 1, l.trim())))
        .find(|(_, l)| l.contains(&field) && !l.starts_with("self.") && !l.starts_with('#'))
}

/// True when the `__init__` above line `n`, counted from 1, holds two
/// statements: the call of the base and that line.
pub fn whole(lines: &[&str], n: usize) -> bool {
    let above = lines.get(..n).unwrap_or_default();
    let Some(def) = above.iter().rposition(|l| l.trim().starts_with("def __init__(")) else {
        return false;
    };
    let depth = lines.get(def).map_or(0, |l| indent(l));
    let body = lines.iter().skip(def + 1).filter(|l| !l.trim().is_empty());
    let body = body.filter(|l| !l.trim().starts_with('#')).take_while(|l| indent(l) > depth);
    body.count() == 2
}
