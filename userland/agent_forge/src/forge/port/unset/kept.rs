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
//! Where a written file sets an attribute the server lacks: on the
//! server, on a class of its own, on a name bound to the handler class,
//! or as a keyword of a call bound to a name. The files of the coder are read as text, never run.

/// Whether a line of code sets `name`, on an object or as a name of its own.
pub(super) fn sets(code: &str, name: &str) -> bool {
    let code = code.trim();
    let set =
        |rest: &str| rest.starts_with(" = ") || rest.starts_with(": ") || rest.starts_with("=");
    code.match_indices(name).any(|(at, _)| {
        let before = &code[..at];
        let rest = &code[at + name.len()..];
        (before.is_empty() || before.ends_with('.')) && set(rest) && !rest.starts_with("==")
    })
}

/// The class, when the first line of `text` that sets `name` sets it on
/// `self` in a class with no server among its bases.
pub(super) fn wrapper(text: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let k = lines.iter().position(|l| sets(l, name))?;
    lines[k].trim().starts_with(&format!("self.{name}")).then_some(())?;
    let class = lines[..k].iter().rev().find_map(|l| l.strip_prefix("class "))?;
    let (class, bases) = class.split_once('(').unwrap_or((class.trim_end_matches(':'), ""));
    (!bases.contains("Server")).then(|| class.trim().to_string())
}

/// The name and the class, when the first line of `text` that sets `name`
/// sets it on a name a line binds to a class that is no server.
pub(super) fn aliased(text: &str, name: &str) -> Option<(String, String)> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let k = lines.iter().position(|l| sets(l, name))?;
    let (var, _) = lines[k].split_once(&format!(".{name}"))?;
    let class = lines.iter().find_map(|l| l.strip_prefix(&format!("{var} = ")))?;
    let declared = format!("class {class}(");
    let handler = lines.iter().any(|l| l.starts_with(&declared) && !l.contains("Server"));
    handler.then(|| (var.to_string(), class.to_string()))
}

/// The name and the call, when a line of `text` binds a name to a call that
/// is no server and passes `name` to it as a keyword:
/// `server = SimpleNamespace(todos={}, next_id=1)` for next_id.
pub(super) fn keyword(text: &str, name: &str) -> Option<(String, String)> {
    text.lines().map(str::trim).find_map(|l| {
        let (var, call) = l.split_once(" = ")?;
        let (callee, args) = call.split_once('(')?;
        let named = |w: &str| w.chars().all(|c| c.is_alphanumeric() || c == '_');
        let passed = args.match_indices(&format!("{name}=")).any(|(at, _)| {
            let before = args[..at].trim_end();
            (before.is_empty() || before.ends_with(','))
                && !args[at..].starts_with(&format!("{name}=="))
        });
        let plain = named(var) && !callee.contains("Server") && !callee.contains(' ');
        (plain && passed).then(|| (var.to_string(), callee.to_string()))
    })
}
