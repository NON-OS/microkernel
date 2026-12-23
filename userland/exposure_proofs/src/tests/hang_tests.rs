// NONOS Operating System (AGPL-3.0-or-later)
//! The capability rows on a screen of any width: no name is broken, nothing is
//! lost or added, and every further line stands under the first name.

use super::model::{entry, masks};
use crate::command::builtin::audit::agent::agent;
use crate::command::builtin::audit::format::{CAPS_AT, HEADING, VALUE_AT};
use crate::command::builtin::audit::join::join;
use crate::command::builtin::audit::table::line;
use crate::term::util::hang;

fn words(lines: &[Vec<u8>]) -> Vec<String> {
    let all = lines.iter().map(|l| String::from_utf8(l.clone()).unwrap()).collect::<Vec<_>>();
    all.join(" ").split_whitespace().map(String::from).collect()
}

/// `line` broken for `cols`, held to what a row on a screen must be.
fn broken(line: &[u8], at: usize, cols: usize) -> Vec<Vec<u8>> {
    let out = hang(line, at, cols);
    assert_eq!(words(&out), words(&[line.to_vec()]), "{cols}: a word is lost or broken");
    if out.len() == 1 {
        assert!(line.len() <= cols, "{cols}: a long row is not broken");
        return out;
    }
    let indent = |l: &[u8]| l.iter().take_while(|b| **b == b' ').count();
    let hung = indent(&out[1]);
    for (i, l) in out.iter().enumerate().skip(1) {
        assert!(l.len() <= cols, "{cols}: {}", String::from_utf8_lossy(l));
        assert_eq!(indent(l), hung, "{cols}: line {i} leaves the column");
        let ends = l.last().is_some_and(|b| matches!(b, b',' | b';'));
        assert!(ends || i + 1 == out.len(), "{cols}: line {i} ends inside the list");
    }
    out
}

#[test]
fn a_right_is_never_broken_at_any_width() {
    for (n, m) in masks().into_iter().step_by(11).enumerate() {
        let rows = join(&entry(9, m, 0), &[(9, b"app.x", n % 2 == 0)]).unwrap();
        for cols in [40, 60, 80, 96, 100, 101, 132, 200] {
            let out = broken(&line(&rows[0]), CAPS_AT, cols);
            if out.len() > 1 && cols >= 132 {
                assert!(out[1].starts_with(&[b' '; CAPS_AT]), "under the heading");
            }
            for l in agent(&rows, b"app.x").iter().filter(|l| l.starts_with(b"  ")) {
                broken(l, VALUE_AT, cols);
            }
        }
    }
}

#[test]
fn a_row_that_fits_and_one_with_no_list_stay_one_line() {
    assert_eq!(hang(b"  7  IPC, Memory", 5, 16), [b"  7  IPC, Memory".to_vec()]);
    assert_eq!(hang(HEADING[0], HEADING[0].len(), 40).len(), 1);
    assert_eq!(hang(b"", 0, 0), [b"".to_vec()]);
    let unsigned = join(&[], &[(4, b"init", false)]).unwrap();
    assert_eq!(hang(&line(&unsigned[0]), CAPS_AT, 60).len(), 1);
}

#[test]
fn a_list_without_room_beside_the_columns_goes_below_them() {
    let row = b"    7  0102030405ff    no     vendor     IPC, GraphicsSurfaceCreate, Debug";
    let out = hang(row, 41, 50);
    assert_eq!(out[0], b"    7  0102030405ff    no     vendor".to_vec());
    assert_eq!(out[1], b"      IPC, GraphicsSurfaceCreate, Debug".to_vec());
}
