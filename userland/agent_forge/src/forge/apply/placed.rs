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

//! A hunk whose search lines occur at more than one place in its file is
//! refused; the next attempt is told each place, with the nearest line above
//! it that occurs once in the file, so that each hunk can start there.

use crate::forge::applied::Applied;

impl Applied {
    /// Hunk `k` of the edit of `path` missed; when every line it searched
    /// for is a line of a sealed test, that test is kept with it, and when
    /// its lines are at several places of the file as it was, so are those.
    pub fn miss(
        &mut self,
        path: String,
        k: usize,
        search: &str,
        sealed: &[(String, String)],
        old: Option<&str>,
    ) {
        self.placed.extend(placed(&path, k, old, search));
        let lines: Vec<&str> = search.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let held = |text: &String| lines.iter().all(|l| text.lines().any(|t| t.trim() == *l));
        let seal = sealed.iter().find(|(_, text)| !lines.is_empty() && held(text));
        if let Some((seal, _)) = seal {
            let pair = (path.clone(), seal.clone());
            if !self.of_seal.contains(&pair) {
                self.of_seal.push(pair);
            }
        }
        self.missed.push((path, k));
    }
}

/// The 1-based lines at which the lines of `search` start in `text`, each
/// line compared without its indent.
fn places(text: &[&str], search: &str) -> Vec<usize> {
    let want: Vec<&str> = search.trim_matches('\n').lines().map(str::trim).collect();
    let fits = |at: &usize| want.iter().enumerate().all(|(j, w)| text[at + j].trim() == *w);
    let last = (text.len() + 1).saturating_sub(want.len());
    match want.iter().all(|w| w.is_empty()) {
        true => Vec::new(),
        false => (0..last).filter(fits).map(|at| at + 1).collect(),
    }
}

/// The nearest line above line `at` whose text occurs once in `text`.
fn anchor<'a>(text: &[&'a str], at: usize) -> Option<(usize, &'a str)> {
    let once = |l: &str| text.iter().filter(|t| t.trim() == l).count() == 1;
    let above = text[..at - 1].iter().enumerate().rev();
    above.map(|(j, l)| (j + 1, l.trim())).find(|(_, l)| !l.is_empty() && once(l))
}

/// What the next attempt is told of hunk `k` of the edit of `path`, when
/// its search lines occur at more than one place of `old`.
fn placed(path: &str, k: usize, old: Option<&str>, search: &str) -> Option<String> {
    let text: Vec<&str> = old?.lines().collect();
    let at = places(&text, search);
    if at.len() < 2 {
        return None;
    }
    let lines: Vec<String> = at.iter().map(usize::to_string).collect();
    let (head, tail) = lines.split_at(lines.len() - 1);
    let mut out = format!(
        "Hunk {} of the edit of {path} searches for lines found at {} places of it, lines {} \
         and {}. A hunk changes one place: give each place its own hunk, its SEARCH starting \
         at the line named for it here and running down to the lines to change.\n",
        k + 1,
        at.len(),
        head.join(", "),
        tail[0]
    );
    for &line in &at {
        match anchor(&text, line) {
            Some((n, above)) => out.push_str(&format!("line {line}: start at line {n}: {above}\n")),
            None => out.push_str(&format!("line {line}: write the whole file with FILE:\n")),
        }
    }
    Some(out)
}
