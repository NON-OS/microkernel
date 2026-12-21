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

//! A kernel source read as tokens rather than as one line of text: comments
//! dropped, `r#name` read as `name`, and a name found whole whatever the
//! spacing or line breaks around it, so a check over it is not passed by a
//! space, a newline, a comment, a raw name or an alias.

use super::measured_tests::tree;
pub(super) use super::source_code::code;

pub(super) fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// What follows each whole-word `word` in `text`, spaces skipped.
pub(super) fn after<'a>(text: &'a str, word: &str) -> Vec<&'a str> {
    text.match_indices(word)
        .filter(|(at, _)| !text[..*at].ends_with(ident))
        .map(|(at, _)| &text[at + word.len()..])
        .filter(|rest| !rest.starts_with(ident))
        .map(str::trim_start)
        .collect()
}

/// The files where a whole-word `word`, comments dropped, is followed by
/// what `next` accepts.
pub(super) fn followed(word: &str, next: impl Fn(&str) -> bool) -> Vec<String> {
    let hits =
        tree().into_iter().filter(|(_, text)| after(&code(text), word).into_iter().any(&next));
    hits.map(|(path, _)| path).collect()
}

/// Whether `rest` is `:: name`, or `>:: name` after a `<Word>`, the path
/// step to the whole word `name`.
pub(super) fn step_to(rest: &str, name: &str) -> bool {
    let rest = rest.strip_prefix('>').map_or(rest, str::trim_start);
    rest.strip_prefix("::").is_some_and(|r| {
        let r = r.trim_start();
        r.starts_with(name) && !r[name.len()..].starts_with(ident)
    })
}

/// Whether `text` names the whole word `word` on the right of a `type`
/// alias, whatever visibility precedes it.
pub(super) fn aliased(text: &str, word: &str) -> bool {
    after(text, "type").into_iter().any(|rest| {
        let named = rest.trim_start_matches(ident).trim_start();
        named
            .strip_prefix('=')
            .is_some_and(|r| !after(&r[..r.find(';').unwrap_or(r.len())], word).is_empty())
    })
}

/// Whether `text` names the whole word `word` inside the arguments of a
/// macro call, `name!(..)`, `name![..]` or `name!{..}`.
pub(super) fn in_macro(text: &str, word: &str) -> bool {
    text.match_indices('!').any(|(at, _)| {
        let args = text[at + 1..].trim_start();
        let Some(open) = args.chars().next().filter(|c| "([{".contains(*c)) else {
            return false;
        };
        let close = match open {
            '(' => ')',
            '[' => ']',
            _ => '}',
        };
        let mut depth = 0usize;
        let end = args.char_indices().find(|(_, c)| {
            depth = if *c == open {
                depth + 1
            } else if *c == close {
                depth - 1
            } else {
                depth
            };
            depth == 0
        });
        text[..at].ends_with(ident)
            && !after(&args[..end.map_or(args.len(), |(e, _)| e)], word).is_empty()
    })
}

/// Whether `rest` renames what precedes it: `as`, then a name.
pub(super) fn renames(rest: &str) -> bool {
    rest.strip_prefix("as").is_some_and(|r| r.starts_with(char::is_whitespace))
}
