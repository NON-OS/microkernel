// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `docs/nav.json` against a checkout: every page placed once, `ship`
//! against `docs/ship-manifest.toml`, and an H1 title on every page a
//! task holds.

use std::fs;
use std::path::Path;

use super::{read, resolve, title_of, Resolved};
use crate::manifest::Section;

/// Resolve the navigation of the `docs/` directory `docs`, whose pages are
/// `pages` (relative, sorted).
pub fn check(docs: &Path, pages: &[String], sections: &[Section]) -> Result<Vec<Resolved>, String> {
    let src = fs::read_to_string(docs.join("nav.json")).map_err(|e| format!("nav.json: {e}"))?;
    let shipped = |p: &str| crate::ships(sections, p);
    let tasks = resolve(&read(&src)?, pages, &shipped)?;
    for p in tasks.iter().flat_map(|t| &t.pages) {
        let page = fs::read_to_string(docs.join(p)).map_err(|e| format!("docs/{p}: {e}"))?;
        if title_of(&page).is_none() {
            return Err(format!("docs/{p}: the first line is not an H1, so the page has no title"));
        }
    }
    Ok(tasks)
}
