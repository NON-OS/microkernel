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

//! The roots the tests of the tool route ask, below run 3 of `/tmp/cc`
//! whose boot word is 0xab: the four roots step 1 refuses at or above the
//! child tree, roots it admits with the root each normalizes to, and roots
//! outside the child tree, of no run, or of bytes the line cannot carry.

/// `run_root("/tmp/cc", 0xab, 3)`, and its word with no run number.
pub(super) const RUN: &str = "/tmp/cc/00000000000000ab.3";
pub(super) const WORD: &str = "/tmp/cc/00000000000000ab";

/// A root with a space and `=` that would read like fields, refused.
pub(super) const FORGED: &str =
    "/tmp/cc/00000000000000ab.3/child/k caps=0x0 measurement=0000000000000000 tool=x";

/// The run, the child tree, and two roots that normalize to it.
pub(super) fn step_one() -> Vec<String> {
    ["", "/child", "/child/.", "/child/k/.."].map(|t| format!("{RUN}{t}")).to_vec()
}

/// Admitted roots, each with the normalized root it gives.
pub(super) fn admitted() -> Vec<(Vec<u8>, String)> {
    let k = format!("{RUN}/child/k");
    let mut out: Vec<(Vec<u8>, String)> =
        ["/child/k", "/child/k/", "/child/./k", "/child/j/../k", "/./child/k", "/child/k/."]
            .iter()
            .map(|t| (format!("{RUN}{t}").into_bytes(), k.clone()))
            .collect();
    out.push((b"/tmp/cc//00000000000000ab.3//child//k".to_vec(), k));
    let deep = format!("{RUN}/child/a/b/c");
    out.push((deep.clone().into_bytes(), deep));
    out.push((format!("{RUN}/child/0").into_bytes(), format!("{RUN}/child/0")));
    out
}

/// Roots refused, none at or above the child tree of the run.
pub(super) fn refused() -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = [
        format!("{RUN}/childx/k"),
        format!("{RUN}/child2"),
        format!("{RUN}/tool/x"),
        format!("{RUN}/child/../tool/x"),
        format!("{RUN}/child/k/../../tool"),
        format!("{RUN}/child/../../00000000000000ab.2/child/k"),
        format!("{WORD}.31/child/k"),
        format!("{WORD}.2/child/k"),
        "/tmp/cc/child/k".to_string(),
        "/tmp/cc".to_string(),
        "/tmp/rustc/00000000000000ab.3/child/k".to_string(),
        "tmp/cc/00000000000000ab.3/child/k".to_string(),
        "child/k".to_string(),
        String::new(),
        "/".to_string(),
        "/..".to_string(),
        "/../tmp/cc/00000000000000ab.3/child/k".to_string(),
        format!("{RUN}/child/k\0x"),
        format!("{RUN}/child/a\n[TOOL-START] x"),
        format!("{RUN}/child/a\r"),
        format!("{RUN}/child/\t"),
        format!("{RUN}/child/\x7f"),
    ]
    .into_iter()
    .map(String::into_bytes)
    .collect();
    out.push([RUN.as_bytes(), b"/child/\xff\xfe"].concat());
    // The line carries printable ASCII alone, no space and no `=`.
    let line = [FORGED, " ", "=", "k caps=0x0", "k=v", "\u{85}", "\u{9b}", "\u{2028}", "\u{e9}"];
    out.extend(line.map(|t| format!("{RUN}/child/{t}").into_bytes()));
    out.push(FORGED.as_bytes().to_vec());
    out
}
