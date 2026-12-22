// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A kept table: made only from a table the parser admits, and giving the
//! same index the parser gave.

use nonos_toolchain_bundle::{write, BundleError, Index, Item, Kind, Mode, Table};

fn file<'a>(path: &'a str, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind: Kind::File, mode: Mode::Program, bytes, root: [0; 32] }
}

fn dir(path: &str) -> Item<'_> {
    Item { path, kind: Kind::Directory, mode: Mode::Directory, bytes: &[], root: [0; 32] }
}

#[test]
fn kept_table_answers_as_the_parsed_index() {
    let (bundle, record) = write("go", &[dir("bin"), file("bin/go", b"elf")]).expect("write");
    let index = Index::parse(&bundle, record.body_len).expect("parse");
    let table = Table::parse(bundle.clone(), record.body_len).expect("kept");
    let kept = table.index();
    assert_eq!(kept.name(), index.name());
    assert_eq!(kept.len(), index.len());
    assert_eq!(kept.find("bin/go"), index.find("bin/go"));
    let need = usize::try_from(record.table_len).expect("fits");
    assert_eq!(table.held(), need, "the bytes past the table are dropped");
}

#[test]
fn kept_table_refuses_what_the_parser_refuses() {
    let (mut bundle, record) = write("go", &[file("go", b"elf")]).expect("write");
    assert_eq!(
        Table::parse(bundle.clone(), record.body_len + 1).map(|_| ()),
        Err(BundleError::BodyLength(record.body_len))
    );
    bundle[0] ^= 1;
    assert_eq!(Table::parse(bundle, record.body_len).map(|_| ()), Err(BundleError::Magic));
    assert_eq!(Table::parse(Vec::new(), 0).map(|_| ()), Err(BundleError::Short));
}
