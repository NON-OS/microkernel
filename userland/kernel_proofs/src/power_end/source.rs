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

//! The kernel's text as the wiring tests read it: less its comments and its
//! spaces, so a test holds the code and not its layout.

/// `src` with its comments and every space taken out.
pub fn flat(src: &str) -> String {
    let code = src.lines().map(|l| l.split("//").next().unwrap_or(""));
    code.flat_map(str::split_whitespace).collect()
}

/// The flat body of `fn name(`.
pub fn body(src: &str, name: &str) -> String {
    let src = flat(src);
    let at = src.find(&format!("fn{name}(")).unwrap_or_else(|| panic!("{name} is gone"));
    let open = at + src[at..].find('{').expect("no body");
    let mut depth = 0;
    let close = src[open..].char_indices().find(|&(_, c)| {
        depth += i32::from(c == '{') - i32::from(c == '}');
        depth == 0
    });
    src[open + 1..open + close.expect("never closes").0].to_string()
}
