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

//! The pack writer. Layout, every number LEB128:
//!
//! `NDOC`, version byte; sections (title, first page, page count); pages
//! (path, title, section, block offset, block length); terms in byte order
//! (word, postings byte length, postings of page, heading, weight); then
//! the encoded block trees, one per page, links already resolved.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::known::{anchors, Known};
use super::links::{resolve, Broken};
use super::put::{put_blocks, put_str, put_uint};
use super::terms::page_words;
use super::walk::{each_link, title};
use crate::block::Block;
use crate::parse;

pub const MAGIC: &[u8; 4] = b"NDOC";
pub const VERSION: u8 = 1;

/// A page that goes into the pack. Pages arrive grouped by section.
pub struct PageIn<'a> {
    /// The path under `docs/`, such as `using/terminal.md`.
    pub path: &'a str,
    pub section: u32,
    pub src: &'a str,
}

/// A link the pack could not resolve. Its target in the pack reads
/// `broken:` and the target as written.
#[derive(Debug, PartialEq, Eq)]
pub struct Problem {
    pub page: String,
    pub target: String,
    pub why: Broken,
}

/// Build a pack from section titles, the shipped pages, the pages under
/// `docs/` left out (path and source, for `web:` links and their anchors),
/// and a test for a repository path.
pub fn build(
    sections: &[&str],
    pages: &[PageIn],
    others: &[(&str, &str)],
    in_repo: &dyn Fn(&str) -> bool,
) -> (Vec<u8>, Vec<Problem>) {
    let mut trees: Vec<Vec<Block>> = pages.iter().map(|p| parse(p.src)).collect();
    let known = Known {
        shipped: pages.iter().zip(&trees).map(|(p, b)| (p.path, anchors(b), p.src)).collect(),
        others: others.iter().map(|(p, s)| (*p, anchors(&parse(s)), *s)).collect(),
        in_repo,
    };
    let mut problems = Vec::new();
    for (p, blocks) in pages.iter().zip(trees.iter_mut()) {
        let mut fix = |t: &mut String| match resolve(&known, p.path, t) {
            Ok(r) => *t = r,
            Err(why) => {
                problems.push(Problem { page: p.path.into(), target: t.clone(), why });
                *t = alloc::format!("broken:{t}");
            }
        };
        each_link(blocks, &mut fix);
    }
    let titles: Vec<String> = pages.iter().zip(&trees).map(|(p, b)| title(p.path, b)).collect();
    let mut index: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (i, b) in trees.iter().enumerate() {
        for h in page_words(&titles[i], b) {
            let post = index.entry(h.word).or_default();
            put_uint(post, i as u32);
            put_uint(post, h.heading);
            put_uint(post, h.weight);
        }
    }
    let mut out = Vec::from(&MAGIC[..]);
    out.push(VERSION);
    put_uint(&mut out, sections.len() as u32);
    for (s, name) in sections.iter().enumerate() {
        let first = pages.iter().position(|p| p.section == s as u32).unwrap_or(0);
        put_str(&mut out, name);
        put_uint(&mut out, first as u32);
        put_uint(&mut out, pages.iter().filter(|p| p.section == s as u32).count() as u32);
    }
    let mut blob = Vec::new();
    put_uint(&mut out, pages.len() as u32);
    for (i, p) in pages.iter().enumerate() {
        let at = blob.len();
        put_blocks(&mut blob, &trees[i]);
        put_str(&mut out, p.path);
        put_str(&mut out, &titles[i]);
        put_uint(&mut out, p.section);
        put_uint(&mut out, at as u32);
        put_uint(&mut out, (blob.len() - at) as u32);
    }
    put_uint(&mut out, index.len() as u32);
    for (word, post) in &index {
        put_str(&mut out, word);
        put_uint(&mut out, post.len() as u32);
        out.extend_from_slice(post);
    }
    out.extend_from_slice(&blob);
    (out, problems)
}
