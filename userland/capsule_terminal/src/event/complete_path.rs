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

//! Tab completion of a word naming a file: the names in the folder the word
//! points into, not every path under it. `docs/no` looks in `docs` for what
//! begins with `no`; `no` looks in the working folder. A folder is offered
//! with its slash, a hidden name only when the word begins with a dot, and
//! the names are shown as they are in the folder, not as whole paths.

use alloc::vec::Vec;

/// The folder part of `word`, its slash kept, and the name being typed.
pub fn split(word: &[u8]) -> (&[u8], &[u8]) {
    match word.iter().rposition(|&b| b == b'/') {
        Some(i) => word.split_at(i + 1),
        None => (b"", word),
    }
}

/// The names directly in `dir`, an absolute folder, from a listing of what
/// lies under it: each once, in the order listed, a folder with a slash.
pub fn children<S: AsRef<[u8]>>(dir: &[u8], paths: &[S]) -> Vec<Vec<u8>> {
    let mut base = dir.to_vec();
    if base.last() != Some(&b'/') {
        base.push(b'/');
    }
    let mut names: Vec<Vec<u8>> = Vec::new();
    for p in paths {
        let Some(rest) = p.as_ref().strip_prefix(base.as_slice()) else { continue };
        let cut = rest.iter().position(|&b| b == b'/');
        let mut name = rest[..cut.unwrap_or(rest.len())].to_vec();
        if name.is_empty() {
            continue;
        }
        if cut.is_some() {
            name.push(b'/');
        }
        // A folder can come both as itself and through what it holds.
        let file = name.strip_suffix(b"/").unwrap_or(&name).to_vec();
        match names.iter().position(|n| n.strip_suffix(b"/").unwrap_or(n) == file.as_slice()) {
            Some(at) if name.ends_with(b"/") => names[at] = name,
            Some(_) => {}
            None => names.push(name),
        }
    }
    names
}

/// What Tab offers for `word`, given the `names` in the folder it points
/// into: the words it may become, and the names shown when several fit.
pub struct Offer {
    pub words: Vec<Vec<u8>>,
    pub shown: Vec<Vec<u8>>,
}

pub fn offer(word: &[u8], names: &[Vec<u8>]) -> Offer {
    let (head, tail) = split(word);
    let hidden = tail.first() == Some(&b'.');
    let fit: Vec<&Vec<u8>> = names
        .iter()
        .filter(|n| n.starts_with(tail) && (hidden || n.first() != Some(&b'.')))
        .collect();
    Offer {
        words: fit.iter().map(|n| [head, n.as_slice()].concat()).collect(),
        shown: fit.into_iter().cloned().collect(),
    }
}

/// What Tab adds after `word` when `words` are what it may become: what
/// they all begin with past it, and a space after a single file, which is
/// whole. A single folder keeps its slash, to go on into it.
pub fn extension(word: &[u8], words: &[Vec<u8>]) -> Vec<u8> {
    let Some(first) = words.first() else { return Vec::new() };
    let mut n = first.len();
    for w in &words[1..] {
        n = n.min(first.iter().zip(w).take_while(|(a, b)| a == b).count());
    }
    let mut ext = first.get(word.len()..n).unwrap_or(b"").to_vec();
    if words.len() == 1 && !first.ends_with(b"/") {
        ext.push(b' ');
    }
    ext
}
