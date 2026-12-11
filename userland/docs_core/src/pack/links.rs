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

//! Link targets resolved at pack time. A target becomes one of:
//! `doc:<page>#<anchor>` for a page in the pack, `web:<page>#<anchor>` for a
//! page under `docs/` the image leaves out, `src:<repository path>` for a
//! file of the repository, or the URL itself for `http:`, `https:` and
//! `mailto:`. Paths are relative to `docs/`; a path that climbs above it is
//! a repository path.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Why a link could not be resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// No file or page at the path.
    NoTarget,
    /// The page exists and has no heading with the anchor.
    NoAnchor,
}

/// What the resolver can ask about the tree.
pub trait Tree {
    /// The index of a shipped page at a `docs/`-relative path.
    fn shipped(&self, page: &str) -> Option<usize>;
    /// Whether a page at a `docs/`-relative path exists but is not shipped.
    fn unshipped(&self, page: &str) -> bool;
    /// Whether a page, shipped or not, has a heading with this anchor.
    fn has_anchor(&self, page: &str, anchor: &str) -> bool;
    /// Whether a repository-relative path is a file or directory.
    fn in_repo(&self, path: &str) -> bool;
}

/// Resolve `target`, written on the page at `from`.
pub fn resolve(tree: &dyn Tree, from: &str, target: &str) -> Result<String, Broken> {
    if ["http://", "https://", "mailto:"].iter().any(|p| target.starts_with(p)) {
        return Ok(String::from(target));
    }
    let (path, anchor) = match target.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (target, None),
    };
    let (docs, rel) =
        if path.is_empty() { (true, String::from(from)) } else { join(dir_of(from), path) };
    if !docs {
        return if tree.in_repo(&rel) { Ok(format!("src:{rel}")) } else { Err(Broken::NoTarget) };
    }
    let page = if rel.ends_with(".md") {
        rel.clone()
    } else if tree.shipped(&readme(&rel)).is_some() || tree.unshipped(&readme(&rel)) {
        readme(&rel)
    } else {
        let repo = format!("docs/{rel}");
        return if tree.in_repo(&repo) { Ok(format!("src:{repo}")) } else { Err(Broken::NoTarget) };
    };
    let scheme = if tree.shipped(&page).is_some() {
        "doc"
    } else if tree.unshipped(&page) {
        "web"
    } else {
        return Err(Broken::NoTarget);
    };
    match anchor {
        Some(a) if !a.is_empty() => {
            if !tree.has_anchor(&page, a) {
                return Err(Broken::NoAnchor);
            }
            Ok(format!("{scheme}:{page}#{a}"))
        }
        _ => Ok(format!("{scheme}:{page}")),
    }
}

fn readme(dir: &str) -> String {
    if dir.is_empty() {
        String::from("README.md")
    } else {
        format!("{dir}/README.md")
    }
}

fn dir_of(page: &str) -> &str {
    page.rfind('/').map_or("", |i| &page[..i])
}

/// Join a relative path onto a `docs/` directory, from the repository
/// root. The flag is true and the path `docs/`-relative when the result is
/// under `docs/`; otherwise the path is repository-relative. A path that
/// climbs above the repository is kept as `..` and finds nothing.
fn join(dir: &str, rel: &str) -> (bool, String) {
    let mut parts: Vec<&str> =
        core::iter::once("docs").chain(dir.split('/')).filter(|p| !p.is_empty()).collect();
    for p in rel.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return (false, String::from(".."));
                }
            }
            _ => parts.push(p),
        }
    }
    match parts.split_first() {
        Some((&"docs", rest)) => (true, rest.join("/")),
        _ => (false, parts.join("/")),
    }
}
