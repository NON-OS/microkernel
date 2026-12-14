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
//! The steps of `nonos dev publish` with a quote (ADR 0003), held to the
//! shipping Terminal source: the quote is asked before the proposal and
//! named as its anchor 3; the quoted receipt is written before the sealed
//! index goes to the market, and a failed write lists nothing; with no TPM
//! the line says the listing is for this machine only.

const DIR: &str = "../../capsule_terminal/src/command/builtin/dev/";
const PUBLISH: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish.rs");
const QUOTE: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_quote.rs");
const JOB: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_job.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("no {needle} in {DIR}"))
}

#[test]
fn the_quote_is_asked_first_and_names_anchor_3() {
    let quote = at(PUBLISH, "super::publish_quote::ask(state, &r, name)");
    assert!(quote < at(PUBLISH, "super::devkey::ask(&doc)"));
    assert!(PUBLISH.contains("Some((hash, _)) => proposal_quoted(&built, key, *hash),"));
    assert!(PUBLISH.contains("None => proposal(&built, key),"));
    assert!(QUOTE.contains("let q = Quote { app: name.as_bytes(), caps, receipt: &r.receipt"));
}

#[test]
fn the_quoted_receipt_is_written_before_the_listing_and_a_failure_lists_nothing() {
    let written = at(QUOTE, "vfs::write_file(k.owner, &k.at, &receipt)");
    let refused = at(QUOTE, "was not listed\").as_bytes());\n            return 1;");
    assert!(written < refused && refused < at(QUOTE, "listed(out, name, key, index)"));
    assert!(
        QUOTE.contains("abspath(state, format!(\"{name}/{}\", layout::receipt(name)).as_bytes())")
    );
    assert!(JOB.contains("list(out, name, &self.key, &index, self.kept.as_ref())"));
    assert!(PUBLISH.contains("list(&mut out, name, &key, &index, kept.as_ref())"));
    assert!(!JOB.contains("listed(out, name, &self.key, &index)"), "no path skips the write");
}

#[test]
fn no_tpm_lists_for_this_machine_only_and_every_other_refusal_signs_nothing() {
    assert!(QUOTE.contains("const ENODEV: i32 = -19;"));
    let no_tpm = &QUOTE[at(QUOTE, "Err(ENODEV) => {")..];
    assert!(no_tpm[..at(no_tpm, "Ok(None)")].contains("is listed for this machine only"));
    assert!(QUOTE.contains("Err(_) => Err(format!(\"nonos dev publish: no quote of {name} was made; nothing signed\")),"));
}
