// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether a Launchpad entry answers what was typed: its label, or a name
//! its app also goes by, holds the query, case folded. Pure, for the host
//! proofs.

/// Other names an app goes by: the Editor calls itself NONOS Docs.
const ALSO: [(&[u8], &[u8]); 1] = [(b"Editor", b"Docs")];

/// Whether `label`, or a name its app also goes by, holds `query`.
pub(crate) fn found(label: &[u8], query: &str) -> bool {
    matches(label, query) || ALSO.iter().any(|&(of, also)| of == label && matches(also, query))
}

fn matches(label: &[u8], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.as_bytes();
    if q.len() > label.len() {
        return false;
    }
    let fold = |b: u8| b.to_ascii_lowercase();
    label.windows(q.len()).any(|w| w.iter().map(|&b| fold(b)).eq(q.iter().map(|&b| fold(b))))
}
