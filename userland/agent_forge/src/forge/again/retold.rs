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

/// How what an attempt is told says that a note it is given was given to
/// an attempt before as well: a coder stuck on it is asked of the larger
/// coder, as one stuck on its error is (`steps.rs`).
pub const RETOLD: &str = "An attempt before was given the note that starts";

/// What to add to the notes of a red attempt when one of them was in what
/// an attempt before was told (`told` holds what each was told): its change failed again in another way and
/// left that cause as it was (benchmark projects 41-kv-store and
/// 43-url-shortener, a note on the handler told twice in a row in a run,
/// each time with another error, so the larger coder was never asked).
/// Nothing when no note was told before.
pub fn retold(told: Option<&str>, notes: &str) -> String {
    let Some(told) = told else { return String::new() };
    // An edit moves the line a note names and rewrites the code it quotes,
    // and it is still the same note.
    let told: Vec<String> = told.lines().map(|l| unquoted(&unlined(l))).collect();
    let Some(line) = notes
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && told.iter().any(|t| t.contains(&unquoted(&unlined(l)))))
    else {
        return String::new();
    };
    // A colon inside quoted code would cut the quote in two.
    let mut quoted = false;
    let end = line.find(|c| {
        quoted ^= c == '`';
        c == ':' && !quoted
    });
    let start = end.map_or(line, |k| &line[..k]);
    format!(
        "\n{RETOLD} `{start}` as well, and its change did not act on it. Do what that note \
         says.\n"
    )
}

fn unlined(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("line") {
        let after = &rest[at + 4..];
        let after = after.strip_prefix('s').unwrap_or(after);
        let mut list = after.strip_prefix(' ').unwrap_or(after);
        out.push_str(&rest[..rest.len() - list.len()]);
        loop {
            let digits = list.len() - list.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            if digits == 0 {
                break;
            }
            out.push('#');
            list = &list[digits..];
            let Some(sep) = [", ", " and "].into_iter().find(|s| list.starts_with(s)) else {
                break;
            };
            out.push_str(sep);
            list = &list[sep.len()..];
        }
        rest = list;
    }
    out + rest
}

fn unquoted(text: &str) -> String {
    text.split('`')
        .enumerate()
        .map(|(k, part)| if k % 2 == 1 { "" } else { part })
        .collect::<Vec<_>>()
        .join("`")
}
