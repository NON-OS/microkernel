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
//! The code against abi/receipt_chain.toml: the framing, the chain
//! domains, the limits, the link kinds, every closed value set, and each
//! the fields of link body in the table order and sizes. A change to either
//! side alone fails here.

mod common;
mod spec_table;

use nonos_receipt::*;
use spec_table::{fields, get, inline, number, size, table, values};

#[test]
fn the_framing_and_chain_are_the_tables() {
    let t = table();
    assert_eq!(number(&get(&t, "", "version")), u64::from(VERSION));
    assert_eq!(get(&t, "", "magic").as_bytes(), MAGIC);
    assert_eq!(get(&t, "", "endian"), "little");
    assert_eq!(number(&get(&t, "header", "size_bytes")) as usize, HEADER_LEN);
    let lc = get(&t, "header", "link_count");
    assert_eq!(
        (inline(&lc, "offset"), inline(&lc, "const")),
        (Some("10".into()), Some(LINK_COUNT.to_string()))
    );
    assert_eq!(inline(&get(&t, "header", "version"), "offset"), Some("8".into()));
    assert_eq!(inline(&get(&t, "header", "reserved"), "offset"), Some("12".into()));
    assert_eq!(number(&get(&t, "link_head", "size_bytes")) as usize, LINK_HEAD_LEN);
    assert_eq!(number(&get(&t, "attachment_head", "size_bytes")) as usize, ATTACHMENT_HEAD_LEN);
    for (field, at) in [("kind", "0"), ("reserved", "2"), ("len", "4")] {
        assert_eq!(inline(&get(&t, "link_head", field), "offset"), Some(at.into()), "{field}");
    }
    assert_eq!(get(&t, "chain", "hash"), "blake3");
    assert_eq!(get(&t, "chain", "genesis").as_bytes(), GENESIS_DOMAIN);
    assert_eq!(get(&t, "chain", "link").as_bytes(), LINK_DOMAIN);
    assert_eq!(get(&t, "chain", "recipe").as_bytes(), RECIPE_DOMAIN);
    assert_eq!(number(&get(&t, "chain", "head_after")) as usize, HEAD_AFTER);
}

#[test]
fn the_limits_are_the_tables() {
    let t = table();
    for (key, code) in [
        ("max_text", MAX_TEXT),
        ("max_body", MAX_BODY),
        ("max_cert", MAX_CERT),
        ("max_seals", MAX_SEALS),
        ("max_inferences", MAX_INFERENCES),
    ] {
        assert_eq!(number(&get(&t, "limits", key)) as usize, code, "{key}");
    }
}

#[test]
fn each_link_has_the_tables_kind() {
    let t = table();
    for link in LINKS {
        assert_eq!(
            number(&get(&t, &format!("links.{}", link.name()), "kind")),
            u64::from(link.kind())
        );
    }
    let listed = t.keys().filter(|(s, k)| s.starts_with("links.") && k == "kind").count();
    assert_eq!(listed, LINKS.len(), "the table has a link the code lacks");
}

#[test]
fn every_closed_value_has_the_tables_set() {
    let t = table();
    let f = |link: &str| get(&t, &format!("links.{link}"), "fields");
    assert_eq!(values(&f("tests"), "origin"), [Origin::TaskGraph as u8, Origin::Person as u8]);
    assert_eq!(values(&f("source"), "vcs"), [0, 1, 2]);
    assert_eq!(
        values(&f("build"), "author"),
        [Author::Person as u8, Author::Agent as u8, Author::VendorCi as u8]
    );
    let outcome = get(&t, "links.results", "outcome");
    let result = [Verdict::Fail as u8, Verdict::Pass as u8, Verdict::NotRun as u8];
    assert_eq!(values(&outcome, "result"), result);
    for b in 0..=255u8 {
        assert_eq!(Origin::of(b).is_some(), b < 2);
        assert_eq!(Author::of(b).is_some(), b < 3);
        assert_eq!(Verdict::of(b).is_some(), b < 3);
    }
}

/// The body of the sample for `link` is its fixed fields in the table order
/// and sizes, with `variable` bytes for what the table sizes by length.
fn fixed_fields_add_up(link: Link, lengths: usize) {
    let t = table();
    let mut fixed = 0;
    let variable = ["text", "bytes", "[u8[32]] * inference_count", "[outcome] * count", "u8[len]"];
    for (name, ty) in fields(&get(&t, &format!("links.{}", link.name()), "fields")) {
        match size(&ty) {
            Some(n) => fixed += n,
            None => assert!(variable.contains(&ty.as_str()), "{name}: type {ty}"),
        }
    }
    assert_eq!(common::body(link).len(), fixed + lengths, "{link:?}");
}

#[test]
fn each_body_is_its_fields_in_the_tables_order_and_sizes() {
    let r = common::receipt();
    fixed_fields_add_up(Link::Tests, 0);
    fixed_fields_add_up(Link::Source, 2 + 20);
    fixed_fields_add_up(Link::Build, 2 + r.build.target.len() + 32 * r.build.inferences.len());
    fixed_fields_add_up(Link::Proofs, 2 + r.proofs.toolchain.len());
    fixed_fields_add_up(Link::Admission, 2 + r.admission.cert.len());
    let outcomes: usize = r.results.outcomes.iter().map(|o| 2 + o.path.len() + 1 + 4).sum();
    fixed_fields_add_up(Link::Results, outcomes);
    assert_eq!(common::body(Link::Quote), r.quote.document, "the document is the whole body");
    let admission = get(&table(), "links.admission", "kinds");
    assert_eq!(
        admission,
        r#"{1 = "vendor", 2 = "path only", 3 = "developer root", 4 = "local build"}"#
    );
    assert_eq!(EVENT_BODY_LEN, 65);
}

#[test]
fn each_attachment_kind_has_the_tables_number_and_once_rule() {
    let t = table();
    for k in KINDS {
        let v = get(&t, "attachments", k.name());
        assert_eq!(inline(&v, "kind"), Some(k.number().to_string()), "{k:?}");
        assert_eq!(inline(&v, "once"), Some(k.once().to_string()), "{k:?}");
    }
    let listed = t.keys().filter(|(s, _)| s == "attachments").count();
    assert_eq!(listed, KINDS.len(), "the table has an attachment kind the code lacks");
    for (field, at) in [("kind", "0"), ("reserved", "2"), ("len", "4")] {
        assert_eq!(inline(&get(&t, "attachment_head", field), "offset"), Some(at.into()));
    }
}
