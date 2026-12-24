// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The release table of toolchain starts: a table read back as written,
//! the header that holds no row, and each refusal of the start table page.

use nonos_toolchain_bundle::{
    parse_starts, write_starts, Name, Program, StartRow, StartsError, MAX_STARTS,
    STARTS_HEADER_LEN, START_IMAGE_MAX, START_ROW_LEN,
};

fn row(program: &str, offset: u64) -> StartRow {
    StartRow {
        program: Program::parse(program).expect("program"),
        bundle: Name::parse("llvm").expect("bundle"),
        offset,
        len: 8192,
        manifest: [7; 32],
    }
}

/// A table of rows `cc` and `ld-lld`, then the byte at `at` of it set.
fn poked(at: usize, value: u8) -> Result<Vec<StartRow>, StartsError> {
    let mut file = write_starts(&[row("cc", 0), row("ld-lld", 4096)]).expect("table");
    file[at] = value;
    parse_starts(&file)
}

/// A table of one row with the eight bytes at `at` of the row set.
fn row_long(at: usize, value: u64) -> Result<Vec<StartRow>, StartsError> {
    let mut file = write_starts(&[row("cc", 0)]).expect("table");
    let at = STARTS_HEADER_LEN + at;
    file[at..at + 8].copy_from_slice(&value.to_le_bytes());
    parse_starts(&file)
}

#[test]
fn table_read_back_sorted() {
    let rows = [row("ld-lld", 4096), row("cc", 0)];
    let file = write_starts(&rows).expect("table");
    assert_eq!(file.len(), STARTS_HEADER_LEN + 2 * START_ROW_LEN);
    assert_eq!(parse_starts(&file), Ok(vec![rows[1], rows[0]]));
}

#[test]
fn header_alone_holds_no_row() {
    let file = write_starts(&[]).expect("table");
    assert_eq!(file.len(), STARTS_HEADER_LEN);
    assert_eq!(parse_starts(&file), Ok(vec![]));
}

#[test]
fn header_refusals() {
    let file = write_starts(&[row("cc", 0)]).expect("table");
    assert_eq!(parse_starts(&[]), Err(StartsError::Length(0)), "an empty file");
    assert_eq!(parse_starts(&file[..15]), Err(StartsError::Length(15)), "a header cut short");
    let cut = file.len() - 1;
    assert_eq!(parse_starts(&file[..cut]), Err(StartsError::Length(cut as u64)), "a row cut short");
    let long = [&file[..], &[0u8]].concat();
    assert_eq!(parse_starts(&long), Err(StartsError::Length(long.len() as u64)), "a byte past");
    assert_eq!(poked(0, b'X'), Err(StartsError::Magic));
    assert_eq!(poked(8, 2), Err(StartsError::Version(2)));
    assert_eq!(poked(12, 65), Err(StartsError::Count(65)));
    let two = write_starts(&[row("cc", 0), row("ld-lld", 4096)]).expect("table");
    assert_eq!(poked(12, 3), Err(StartsError::Length(two.len() as u64)), "a count off its rows");
}

#[test]
fn row_name_refusals() {
    let at = STARTS_HEADER_LEN;
    assert_eq!(poked(at, b'C'), Err(StartsError::Program(0)), "an uppercase letter");
    assert_eq!(poked(at, b'1'), Err(StartsError::Program(0)), "a digit first");
    assert_eq!(poked(at + 1, b'.'), Err(StartsError::Program(0)), "a dot");
    assert_eq!(poked(at + 3, b'x'), Err(StartsError::Program(0)), "a byte after the NUL");
    assert_eq!(poked(at + 32, b'L'), Err(StartsError::Bundle(0)), "a bundle off its rule");
    assert_eq!(poked(at + 32, 0), Err(StartsError::Bundle(0)), "a NUL before the name");
    assert_eq!(poked(at + 37, b'x'), Err(StartsError::Bundle(0)), "a byte after its NUL");
    assert_eq!(poked(at + 127, 1), Err(StartsError::Reserved(0)), "the zeros of a row");
    assert!(Program::parse(&"a".repeat(24)).is_some());
    assert!(Program::parse(&"a".repeat(25)).is_none());
    assert!(Program::parse("").is_none());
    let mut file = write_starts(&[row("cc", 0)]).expect("table");
    file[at..at + 25].fill(b'a');
    assert_eq!(parse_starts(&file), Err(StartsError::Program(0)), "a field of 25 bytes");
}

#[test]
fn order_refusals() {
    let file = write_starts(&[row("cc", 0), row("ld-lld", 4096)]).expect("table");
    let (header, rows) = file.split_at(STARTS_HEADER_LEN);
    let swapped = [header, &rows[START_ROW_LEN..], &rows[..START_ROW_LEN]].concat();
    assert_eq!(parse_starts(&swapped), Err(StartsError::Order(1)), "out of order");
    let twice = [header, &rows[..START_ROW_LEN], &rows[..START_ROW_LEN]].concat();
    assert_eq!(parse_starts(&twice), Err(StartsError::Order(1)), "a program twice");
    assert_eq!(write_starts(&[row("cc", 0), row("cc", 4096)]), Err(StartsError::Order(1)));
}

#[test]
fn range_refusals() {
    assert_eq!(row_long(64, 4095), Err(StartsError::Offset(0)), "off the page");
    assert_eq!(row_long(72, 0), Err(StartsError::Size(0)), "an empty image");
    assert_eq!(row_long(72, START_IMAGE_MAX + 1), Err(StartsError::Size(0)), "past 256 MiB");
    assert!(row_long(72, START_IMAGE_MAX).is_ok(), "256 MiB itself");
    let top = u64::MAX - 4095;
    assert_eq!(row_long(64, top), Err(StartsError::Overflow(0)), "a sum that wraps");
    let mut bad = row("cc", 0);
    bad.len = 0;
    assert_eq!(write_starts(&[bad]), Err(StartsError::Size(0)), "the writer holds the rule");
}

#[test]
fn count_bound() {
    let names: Vec<String> = (0..=MAX_STARTS).map(|i| format!("p{i:02}")).collect();
    let rows: Vec<StartRow> = names.iter().map(|n| row(n, 0)).collect();
    let file = write_starts(&rows[..MAX_STARTS]).expect("64 fit");
    assert_eq!(parse_starts(&file).map(|r| r.len()), Ok(MAX_STARTS));
    assert_eq!(write_starts(&rows), Err(StartsError::Count(65)));
}
