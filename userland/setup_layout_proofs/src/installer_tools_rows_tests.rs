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

//! Each row the confirm screen shows of the toolchains fits its column on
//! one line: why none are copied, with every refusal of the tools gate and
//! every listing error behind its prefix, each with the widest value its
//! fields take, the row of a plan with them, and the one row for programs
//! left out and not carried.

use crate::installer_layout_tests::bodies;
use crate::literals::literals;
use crate::{label_w, measure, Face};

fn from(dir: &str, file: &str) -> Vec<String> {
    let all = literals(dir, false).into_iter().filter(|l| l.file == file);
    all.map(|l| l.text).collect()
}

// `text` with each field at its widest: a toolchain past the most a
// stick lists (64), a size, an offset or a sector on a disk of 2 TiB, a
// status, and the longest error a field carries, its own fields as wide.
// A field in brackets is a status.
fn widest(text: &str, nested: &str) -> String {
    let status = "-2147483648";
    let bracketed = text.replace("({e})", &format!("({status})"));
    let mut out = bracketed.replace("{e}", nested).replace("{}", status);
    for (field, value) in [("{over}", "999.9 GB"), ("{i}", "63")] {
        out = out.replace(field, value);
    }
    while let (Some(from), Some(to)) = (out.find('{'), out.find('}')) {
        if to < from {
            break;
        }
        out.replace_range(from..=to, "4294967295");
    }
    out
}

#[test]
fn every_toolchains_row_fits_its_column() {
    let refusals = from("../nonos_disk/src/tools", "gate_text.rs");
    let errors = from("../nonos_disk/src/tools", "error.rs");
    let mut nested = from("../nonos_toolchain_bundle/src", "error.rs");
    nested.extend(from("../nonos_toolchain_bundle/src", "region_error.rs"));
    let e = nested.iter().max_by_key(|t| t.len()).cloned().unwrap_or_default();
    let without = from("../nonos_disk/src/install", "planned_text.rs");
    assert!(refusals.len() >= 5 && errors.len() >= 10 && without.len() >= 4, "read");
    let mut rows: Vec<String> = without;
    rows.extend(refusals.iter().map(|r| widest(&format!("not copied: {r}"), "")));
    rows.extend(refusals.iter().map(|r| widest(&format!("left out at the copy: {r}"), "")));
    rows.extend(errors.iter().map(|t| widest(&format!("not copied: {t}"), &e)));
    rows.push("999.9 GB at LBA 4294967295, copied if allowed again".into());
    rows.push("2 programs over the 100.7 MB store limit, 3 not whole".into());
    for b in bodies() {
        let (m, value) = (&b.m, b.w - 2 * b.m.inset - b.m.label_w);
        for t in &rows {
            let width = measure(t, Face::Body, m.body_px, 0.0);
            assert!(width <= value, "{}: \"{t}\" is {width}, its column {value}", b.at);
        }
        assert!(label_w("TOOLCHAINS", m.label_px) + m.unit <= m.label_w, "{}", b.at);
    }
}
