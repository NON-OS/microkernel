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
//! the line says the listing is for this machine only. The sealed index is
//! kept beside the quoted receipt, and an import hands that file alone to
//! the market as a listing of this machine. A program its trailer does not
//! prove is refused when the build is read, before any key or quote, and
//! the receipt quoted is always the one of the build.

const DIR: &str = "../../capsule_terminal/src/command/builtin/dev/";
const PUBLISH: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish.rs");
const QUOTE: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_quote.rs");
const READ: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_read.rs");
const JOB: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_job.rs");
const IMPORT: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/import.rs");
const DEVKEY: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/devkey.rs");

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
    assert!(written < at(QUOTE, ".and_then(|()| vfs::write_file(k.owner, &k.listing, index));"));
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
    assert!(DEVKEY.contains("pub(super) const ENODEV: i32 = -19;"));
    assert!(QUOTE.contains("use super::devkey::ENODEV;"));
    let no_tpm = &QUOTE[at(QUOTE, "Err(ENODEV) => {")..];
    assert!(no_tpm[..at(no_tpm, "Ok(None)")].contains("is listed for this machine only"));
    assert!(QUOTE.contains("Err(_) => Err(format!(\"nonos dev publish: no quote of {name} was made; nothing signed\")),"));
}

#[test]
fn the_index_is_kept_only_when_quoted_and_an_import_hands_it_over_unchanged() {
    assert!(QUOTE.contains("format!(\"{name}/{}\", layout::listing(name))"));
    let no_tpm = &QUOTE[at(QUOTE, "Err(ENODEV) => {")..];
    assert!(!no_tpm[..at(no_tpm, "Ok(None)")].contains("listing"));
    let read = at(IMPORT, "&layout::listing(name), LISTING_MAX)");
    assert!(read < at(IMPORT, "market(OP_PUBLISH_LOCAL, &index)"));
    assert!(IMPORT.contains("[name] if valid(name) =>"));
    assert!(!IMPORT.contains("write_file"), "an import writes nothing here");
}

#[test]
fn a_program_its_trailer_does_not_prove_is_refused_before_anything_is_asked() {
    let proved = at(READ, "if proves(&program, manifest.required, &root, &trailer).is_err() {");
    assert!(
        proved
            < at(READ, "Ok(Read { manifest, text, program, recipe, tag, trailer, root, receipt })")
    );
    assert!(READ.contains("is not the program its trailer proves; build it again"));
    let read = at(PUBLISH, "super::publish_read::read(state, name)");
    assert!(read < at(PUBLISH, "super::devkey::public_key(&r.manifest.name)"));
    assert!(read < at(PUBLISH, "super::publish_quote::ask(state, &r, name)"));
}

#[test]
fn the_receipt_quoted_is_the_one_of_the_build_even_after_a_publish() {
    let built = at(READ, "let receipt = nonos_dev::built_receipt(&receipt).ok_or_else(|| {");
    assert!(
        built
            < at(READ, "Ok(Read { manifest, text, program, recipe, tag, trailer, root, receipt })")
    );
}
