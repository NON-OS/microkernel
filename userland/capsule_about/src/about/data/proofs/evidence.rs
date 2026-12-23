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

//! The evidence, to take out of the machine: a text of everything on the
//! board with every value whole, and the short code for a screen.

use alloc::format;
use alloc::string::String;

use super::judge::facts::{Facts, Loader};
use super::judge::guide::guide;
use super::judge::programs::Row;
use super::judge::signed::Signed;
use super::judge::text::hex;
use super::judge::Board;

/// Everything, for the clipboard. The TPM key names this machine for as long
/// as the TPM keeps it, and the window says so before it copies.
pub fn text(version: &str, board: &Board, signed: &Signed) -> String {
    let v = &board.verdict;
    let mut out = format!("NØNOS {version} proofs\n{}\n{}\n{}\n", v.title, v.proven, v.open);
    for s in board.steps() {
        let g = guide(s.item);
        out.push_str(&format!("\n{}: {}\n  {}\n", g.title, s.word, s.reason));
        for x in &s.values {
            out.push_str(&format!("  {}: {}\n", x.label, x.text));
        }
    }
    out.push_str("\nPrograms: pid, state, measurement, capabilities, name\n");
    for r in &board.programs {
        let m = r.measurement.map_or_else(|| String::from("none"), |m| hex(&m));
        out.push_str(&format!("{} [{}] {m} {} {}\n", r.pid, r.word, held(r), r.name));
    }
    if let Signed::Checked(c) = signed {
        out.push_str(&format!(
            "\nSigned by the TPM (TPMS_ATTEST): {}\nSignature (TPMT_SIGNATURE): {}\n\
             Key (P-256, x then y): {}\n",
            hex(&c.quote),
            hex(&c.signature),
            hex(&c.key),
        ));
    }
    out
}

/// What a program holds now, or was admitted with when it does not run.
fn held(r: &Row) -> String {
    r.caps.or(r.admitted).map_or_else(|| String::from("none"), |c| format!("{c:#x}"))
}

/// The values any other copy of the release has too, one a line. It holds
/// nothing that names this machine, so it is safe on a screen others see.
pub fn code(version: &str, f: &Facts) -> Option<String> {
    let kernel = f.record.map(|r| r.kernel).filter(|k| *k != [0; 32])?;
    let mut out = format!("NONOS {version}\nkernel {}\n", hex(&kernel));
    let trees = f.trees.unwrap_or_default();
    for (name, tree) in [("kernel root", trees.kernel), ("program root", trees.capsule)] {
        if let Some(t) = tree {
            out.push_str(&format!("{name} {}\n", hex(&t.root)));
        }
    }
    if let Some((l, m)) = f.loader.and_then(|l| Some((l, l.measurement()?))) {
        let by = if matches!(l, Loader::Measured { .. }) { "" } else { ", not measured" };
        out.push_str(&format!("loader {}{by}\n", hex(&m)));
    }
    Some(out)
}
