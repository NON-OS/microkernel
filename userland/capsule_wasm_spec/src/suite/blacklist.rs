// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! run-spec-test.py blacklist and the fnmatch it is read with: `*`
//! alone, matched against the whole text.

/// the blacklist of the run-spec-test.py, matched against "source module field(args)".
pub const SKIPPED: [&str; 3] = [
    "float_exprs.wast:* f32.nonarithmetic_nan_bitpattern*",
    "imports.wast:*",
    "names.wast:* *.wasm \\x00*",
];

/// fnmatch with `*` alone, over the whole text.
pub fn glob(pattern: &str, text: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = text.strip_prefix(first) else { return false };
    let parts: Vec<&str> = parts.collect();
    for (i, part) in parts.iter().enumerate() {
        if i + 1 == parts.len() {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.is_empty()
}
