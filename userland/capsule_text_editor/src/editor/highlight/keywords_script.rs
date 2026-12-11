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

//! The scripting languages' half of the keyword union: Python, the
//! JavaScript and Java family, shell, and the literals they share.

/// Whether `w` is one of these keywords.
pub(super) fn is(w: &[u8]) -> bool {
    matches!(
        w,
        b"def"
            | b"class"
            | b"lambda"
            | b"pass"
            | b"yield"
            | b"with"
            | b"try"
            | b"except"
            | b"finally"
            | b"raise"
            | b"import"
            | b"from"
            | b"global"
            | b"nonlocal"
            | b"async"
            | b"await"
            | b"function"
            | b"var"
            | b"new"
            | b"delete"
            | b"typeof"
            | b"instanceof"
            | b"extends"
            | b"implements"
            | b"interface"
            | b"type"
            | b"public"
            | b"private"
            | b"protected"
            | b"package"
            | b"throw"
            | b"catch"
            | b"finally_"
            | b"true"
            | b"false"
            | b"null"
            | b"nil"
            | b"None"
            | b"True"
            | b"False"
            | b"and"
            | b"or"
            | b"not"
            | b"is"
            | b"then"
            | b"fi"
            | b"elif"
            | b"echo"
            | b"export"
            | b"local"
            | b"unset"
            | b"end"
    )
}
