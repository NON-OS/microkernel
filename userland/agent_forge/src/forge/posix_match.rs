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

//! How each form of `posix_rules` is found on one line of bare code.

/// The words of a line, split at blanks and at `;`, `|`, `&`, `(` and `)`.
pub fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| c.is_whitespace() || ";|&()".contains(c)).filter(|w| !w.is_empty())
}

/// Whether the line, or a command after a `;`, `&&`, `||`, `|`, `then` or
/// `do` on it, starts with `keyword`.
pub fn starts(line: &str, keyword: &str) -> bool {
    line.split([';', '|', '&'])
        .map(|part| {
            let p = part.trim_start();
            ["then ", "do ", "else "].iter().find_map(|k| p.strip_prefix(k)).unwrap_or(p)
        })
        .any(|p| p.trim_start().starts_with(keyword))
}

/// Whether `command` is given a flag, a word starting with `-` right after
/// it, that `bad` refuses; the flag is passed without its dash.
pub fn flag(line: &str, command: &str, bad: fn(&str) -> bool) -> bool {
    let all: Vec<&str> = words(line).collect();
    all.iter().enumerate().any(|(i, w)| {
        *w == command
            && all[i + 1..]
                .iter()
                .map_while(|f| f.strip_prefix('-'))
                .any(|f| !f.is_empty() && f.chars().all(char::is_alphanumeric) && bad(f))
    })
}

/// Whether some `${name...}` on the line has, right after its name, a rest
/// that `bad` takes.
pub fn expansion(line: &str, bad: fn(&str) -> bool) -> bool {
    line.match_indices("${").any(|(at, _)| {
        let rest = line[at + 2..].trim_start_matches(['#', '!']);
        let name = rest.chars().take_while(|c| c.is_alphanumeric() || "_@*".contains(*c)).count();
        name > 0 && bad(&rest[name..])
    })
}

/// `${var:-word}`, `:=`, `:?` and `:+`: the POSIX forms that start with a colon.
pub fn default_form(rest: &str) -> bool {
    rest[1..].starts_with(['-', '=', '?', '+'])
}

/// `((` that opens an arithmetic command: not `$((`, and not a parenthesis
/// inside one.
pub fn arith_command(line: &str) -> bool {
    line.match_indices("((").any(|(at, _)| !line[..at].ends_with(['$', '(']))
}

/// `name=(...)`, `${name[...]}` or `name[i]=`.
pub fn array(line: &str) -> bool {
    let named = |before: &str| before.ends_with(|c: char| c.is_alphanumeric() || c == '_');
    line.match_indices("=(").any(|(at, _)| named(&line[..at]))
        || expansion(line, |rest| rest.starts_with('['))
        || line.contains("[@]")
}

/// `{1..5}` or `{a..e}`: a brace holding `..` and no blank.
pub fn brace_range(line: &str) -> bool {
    line.match_indices('{').any(|(at, _)| {
        let inside = line[at + 1..].split('}').next().unwrap_or_default();
        !line[..at].ends_with('$') && inside.contains("..") && !inside.contains(char::is_whitespace)
    })
}

/// A `while ... read` that stops before a last line with no newline, or
/// whose `read` changes the line it reads.
pub fn lossy_read_loop(line: &str) -> bool {
    let all: Vec<&str> = words(line).collect();
    let Some(read) = all.iter().position(|w| *w == "read") else { return false };
    all[..read].contains(&"while")
        && !(line.contains("||")
            && line.contains("IFS=")
            && all[read + 1..].first().is_some_and(|f| f.starts_with('-') && f.contains('r')))
}

/// An `echo` whose whole text is one variable: `echo "$line"` or
/// `echo ${name}`, with nothing else to print.
pub fn echo_of_variable(line: &str) -> bool {
    let name = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_alphanumeric() || c == '_');
    line.split([';', '|', '&']).any(|part| {
        let p = part.trim();
        let p = ["then ", "do ", "else "].iter().find_map(|k| p.strip_prefix(k)).unwrap_or(p);
        let Some(said) = p.trim_start().strip_prefix("echo ") else { return false };
        let Some(v) = said.trim().strip_prefix('$') else { return false };
        name(v.strip_prefix('{').and_then(|v| v.strip_suffix('}')).unwrap_or(v))
    })
}
