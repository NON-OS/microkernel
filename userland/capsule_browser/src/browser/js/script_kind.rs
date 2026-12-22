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
//! Which scripts are JavaScript at all, from a script element's type and
//! language: the rest are data a page keeps in one.

use alloc::string::String;

use super::ScriptKind;

/*
 * HTML "prepare the script element" steps 8 to 10: no type and no language
 * is JavaScript, an empty type is JavaScript, "module" is a module, and
 * otherwise the type has to be one of the JavaScript MIME types. Anything
 * else is data a page keeps in a script element (JSON, JSON-LD, templates,
 * import maps) and running it would only throw.
 */
/// How a script with these attributes runs, or `None` if it does not.
pub fn script_kind(ty: Option<&str>, language: Option<&str>) -> Option<ScriptKind> {
    let ty = match (ty, language) {
        (Some(t), _) => String::from(t.trim()),
        (None, Some(l)) if !l.is_empty() => alloc::format!("text/{}", l.trim()),
        (None, _) => String::new(),
    };
    if ty.is_empty() {
        return Some(ScriptKind::Classic);
    }
    if ty.eq_ignore_ascii_case("module") {
        return Some(ScriptKind::Module);
    }
    let essence = ty.split(';').next().unwrap_or("").trim();
    JS_TYPES.iter().any(|t| essence.eq_ignore_ascii_case(t)).then_some(ScriptKind::Classic)
}

/* The JavaScript MIME type essences of the MIME Sniffing standard. */
const JS_TYPES: [&str; 16] = [
    "application/ecmascript",
    "application/javascript",
    "application/x-ecmascript",
    "application/x-javascript",
    "text/ecmascript",
    "text/javascript",
    "text/javascript1.0",
    "text/javascript1.1",
    "text/javascript1.2",
    "text/javascript1.3",
    "text/javascript1.4",
    "text/javascript1.5",
    "text/jscript",
    "text/livescript",
    "text/x-ecmascript",
    "text/x-javascript",
];
