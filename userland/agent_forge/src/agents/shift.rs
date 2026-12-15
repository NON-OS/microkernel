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
//! Where the search lines of a hunk stand in a file. They match whole lines
//! only, from the start of a line; a model that drops the indent of the
//! lines it searches for, or adds to it, still names one place when the
//! lines match there once moved left or right as a block, and its replace
//! lines are moved the same way. Without that, a hunk whose search lines
//! match the end of a line keeps the indent of the first line only, and the
//! file it leaves no longer parses. A model also drops or adds a blank
//! line between the lines it copies; lines that match once with blank
//! lines left out of both sides still name that place.

use std::ops::Range;

/// The bytes of `text` the search lines `search` stand for, and the lines
/// that replace them: where they occur once as whole lines, else where
/// they occur once moved as a block, else where they occur once with blank
/// lines left out. None when none of these names one place.
pub fn place(text: &str, search: &str, replace: &str) -> Option<(Range<usize>, String)> {
    let whole: Vec<usize> = (text.match_indices(search).map(|(i, _)| i))
        .filter(|i| *i == 0 || text.as_bytes()[i - 1] == b'\n')
        .collect();
    match whole[..] {
        [at] => Some((at..at + search.len(), replace.to_string())),
        [] => moved(text, search, replace).or_else(|| spaced(text, search, replace)),
        _ => None,
    }
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The least indent of the lines that are not blank.
fn least(lines: &[&str]) -> Option<usize> {
    lines.iter().filter(|l| !blank(l)).map(|l| indent(l)).min()
}

fn moved(text: &str, search: &str, replace: &str) -> Option<(Range<usize>, String)> {
    let want: Vec<&str> = search.lines().collect();
    let from = least(&want)?;
    let mut starts = Vec::new();
    let mut lines = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        starts.push(at);
        lines.push(line.trim_end_matches('\n'));
        at += line.len();
    }
    starts.push(at);
    let same = |block: &[&str]| -> Option<usize> {
        let to = least(block)?;
        let pairs = block.iter().zip(&want);
        let fits = pairs.into_iter().all(|(have, w)| match (blank(have), blank(w)) {
            (true, true) => true,
            (false, false) => have[to..] == w[from..],
            _ => false,
        });
        fits.then_some(to)
    };
    let mut found = (0..lines.len().saturating_sub(want.len() - 1))
        .filter_map(|k| Some((k, same(&lines[k..k + want.len()])?)));
    let (k, to) = found.next()?;
    if found.next().is_some() {
        return None;
    }
    let pad = lines[k..k + want.len()].iter().find(|l| !blank(l) && indent(l) == to)?;
    let pad = &pad[..to];
    let new: String = replace
        .lines()
        .map(|l| match blank(l) {
            true => "\n".to_string(),
            false if indent(l) >= from => format!("{pad}{}\n", &l[from..]),
            false => format!("{}{}\n", &pad[..to.saturating_sub(from - indent(l))], l.trim_start()),
        })
        .collect();
    Some((starts[k]..starts[k + want.len()], new))
}

/// Where the lines of `search` that are not blank occur once among the
/// lines of `text` that are not blank: from the first of them to the end of
/// the last, the blank lines between them included.
fn spaced(text: &str, search: &str, replace: &str) -> Option<(Range<usize>, String)> {
    let want: Vec<&str> = search.lines().filter(|l| !blank(l)).collect();
    let mut kept = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if !blank(line) {
            kept.push((at, at + line.len(), line.trim_end_matches('\n')));
        }
        at += line.len();
    }
    let fits = |k: &usize| want.iter().zip(&kept[*k..]).all(|(w, (_, _, l))| w == l);
    let last = (kept.len() + 1).saturating_sub(want.len());
    let found: Vec<usize> = (0..last).filter(fits).collect();
    match found[..] {
        [k] if !want.is_empty() => {
            Some((kept[k].0..kept[k + want.len() - 1].1, replace.to_string()))
        }
        _ => None,
    }
}
