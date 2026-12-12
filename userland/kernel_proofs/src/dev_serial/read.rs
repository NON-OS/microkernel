// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading Rust source whatever its layout: comments and whitespace go,
//! arguments split at top level, a cfg attribute read to its features.

/// `s` split at every top-level `,` and `|`.
pub fn split_top(s: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (Vec::new(), 0i32, String::new());
    for c in s.chars() {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        if (c == ',' || c == '|') && depth == 0 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

/// The source with comments and every whitespace character removed.
pub fn bare(src: &str) -> String {
    let mut s: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
    while let Some(a) = s.find("/*") {
        let b = s[a..].find("*/").map_or(s.len(), |e| a + e + 2);
        s.replace_range(a..b, "");
    }
    s.retain(|c| !c.is_whitespace());
    s
}

/// The features a trailing `#[cfg(...)]` of `before` asks, all of them.
pub fn cfg_of(before: &str) -> Vec<String> {
    let Some(at) = before.ends_with(")]").then(|| before.rfind("#[cfg(")).flatten() else {
        return Vec::new();
    };
    let attr = &before[at..];
    let inner = attr["#[cfg(".len()..attr.len() - 2].to_string();
    let list = inner.strip_prefix("all(").and_then(|s| s.strip_suffix(')')).unwrap_or(&inner);
    let feats: Vec<String> = split_top(list)
        .iter()
        .map(|f| f.strip_prefix("feature=\"").and_then(|f| f.strip_suffix('"')).map(String::from))
        .collect::<Option<_>>()
        .unwrap_or_else(|| panic!("a cfg this reader does not know: {attr}"));
    feats
}
