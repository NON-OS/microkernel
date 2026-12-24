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

//! A file operand lists as Linux ls lists it: its name as typed, or its
//! long row under `-l`, ahead of every directory and with no total line.

use crate::ls_flags::{parse, LsFlags};
use crate::ls_long::Row;
use crate::ls_order::file_lines;

fn file(name: &str, size: u64, mtime: u64) -> Row {
    Row { name: name.as_bytes().to_vec(), size, is_dir: false, mtime, writable: false }
}

/// The flags `ls <flags> f` reads.
fn flags(cluster: &str) -> LsFlags {
    let argv: [&[u8]; 3] = [b"ls", cluster.as_bytes(), b"f"];
    parse(&argv).expect("known flags").0
}

fn lines(rows: Vec<Row>, flags: LsFlags) -> Vec<String> {
    let out = file_lines(rows, &flags);
    out.into_iter().map(|l| String::from_utf8(l).expect("ascii")).collect()
}

#[test]
fn a_file_lists_as_its_name() {
    let said = lines(vec![file("b.txt", 5, 0), file("/data/a", 9, 0)], flags("-1"));
    assert_eq!(said, ["/data/a", "b.txt"]);
}

#[test]
fn a_long_file_lists_its_row_and_no_total() {
    let long = flags("-l");
    assert!(long.needs_meta());
    let said = lines(vec![file("/toolchains/x/bin/cc", 1234, 0)], long);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("-r-- "), "{}", said[0]);
    assert!(said[0].contains(" 1234 ") && said[0].ends_with(" /toolchains/x/bin/cc"));
}

#[test]
fn files_follow_the_time_and_size_flags() {
    let rows = || vec![file("a", 1, 30), file("b", 9, 10), file("c", 5, 20)];
    let by_time = flags("-t");
    let by_size = flags("-S");
    assert_eq!(lines(rows(), by_time), ["a", "c", "b"]);
    assert_eq!(lines(rows(), by_size), ["b", "c", "a"]);
}

/// ls asks the stat of every operand before the walk, and the walk parts
/// the first directory from the file lines.
#[test]
fn ls_lists_file_operands_before_the_walk() {
    let ls = include_str!("../../../capsule_terminal/src/command/builtin/fs/ls.rs");
    let asked = ls.find("match file_row(state, operand)").expect("the stat is asked");
    let printed = ls.find("file_lines(files, &flags)").expect("the files print");
    let walked = ls.find("walk(state, queue, &flags, header, lead)").expect("the walk");
    assert!(asked < printed && printed < walked);
    assert!(ls.contains("Ok((size, false, mtime, writable)) =>"));
    assert!(ls.contains("if header && (i > 1 || lead) {"));
}
