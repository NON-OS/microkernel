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
//! A module of a package the attempt wrote, imported and not written, is
//! named to the next attempt with the file to write and the names its
//! import takes; a module the attempt wrote, one of no package it wrote, a
//! top level module and a report with no such error say nothing. A name
//! imported from a package of unknown location is read as a module.

use agent_forge::forge::{absent, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(b"x = 1\n".to_vec()) }
}

/// The report of 45-message-board, attempt two, cut to its error.
const REPORT: &str = "tests/sealed/test_message_board.py:7: in <module>\n    \
    from board.client import BoardClient\nE   ModuleNotFoundError: No module named \
    'board.client'\n";

#[test]
fn a_module_left_out_of_a_written_package_is_named_with_its_names() {
    let change = [file("src/board/server.py")];
    let note = absent(&change, REPORT);
    let said = "The module board.client is imported, and the attempt wrote no \
                src/board/client.py: write src/board/client.py, with BoardClient, in full, and \
                in the same answer src/board/server.py again, in full: a file an answer leaves \
                out is not there in the next run.";
    assert!(note.contains(said), "{note}");
    assert_eq!(absent(&change, &format!("{REPORT}{REPORT}")), note, "said once");
    let told = red(&change, &Applied::default(), "", REPORT, None);
    assert!(told.contains(&note), "the next attempt is told it: {told}");
    let gone =
        Change { path: "src/board/client.py".into(), before: Some(b"x\n".to_vec()), after: None };
    assert_eq!(absent(&[file("src/board/server.py"), gone], REPORT), note, "a module taken away");
    let older = format!("    from board.client import Old\n{REPORT}");
    assert_eq!(absent(&change, &older), note, "the names of the import that failed");
    let bare =
        REPORT.replace("    from board.client import BoardClient\n", "    import board.client\n");
    assert!(absent(&change, &bare).contains("write src/board/client.py, in full,"), "no names");
    let deep = REPORT.replace("board.client", "app.board.client");
    let note = absent(&[file("src/app/board/server.py")], &deep);
    assert!(
        note.contains("no src/app/board/client.py")
            && note.contains("src/app/board/server.py again")
    );
    let both = [file("src/board/server.py"), file("src/board/model.py"), file("src/other/x.py")];
    let note = absent(&both, REPORT);
    assert!(note.contains("answer src/board/server.py and src/board/model.py again"), "{note}");
}

/// The report of 46-counter-service, attempt one, cut to its error.
const NAMED: &str = "tests/sealed/test_counter_service.py:8: in <module>\n    from counters \
    import client\nE   ImportError: cannot import name 'client' from 'counters' (unknown \
    location)\n";

#[test]
fn a_module_imported_by_name_from_a_package_of_no_location_is_named() {
    let note = absent(&[file("src/counters/server.py")], NAMED);
    assert_eq!(
        note,
        "\nThe module counters.client is imported, and the attempt wrote no \
         src/counters/client.py: write src/counters/client.py, in full, and in the same answer \
         src/counters/server.py again, in full: a file an answer leaves out is not there in the \
         next run.\n"
    );
    let placed = NAMED.replace(" (unknown location)", " (/tmp/wt/src/counters/__init__.py)");
    assert_eq!(absent(&[file("src/counters/server.py")], &placed), "", "a name, not a module");
    for cut in ["counters' (unknown location)", "' from 'counters"] {
        let odd = NAMED.replace(cut, "counters (unknown location)");
        assert_eq!(absent(&[file("src/counters/server.py")], &odd), "", "{odd}");
    }
}

#[test]
fn a_written_module_another_package_or_no_such_error_says_nothing() {
    for wrote in [
        vec![file("src/board/server.py"), file("src/board/client.py")],
        vec![file("src/board/server.py"), file("src/board/client/__init__.py")],
        vec![file("src/other/server.py")],
        vec![file("src/boarding/server.py")],
    ] {
        assert_eq!(
            absent(&wrote, REPORT),
            "",
            "{:?}",
            wrote.iter().map(|c| &c.path).collect::<Vec<_>>()
        );
    }
    let removed =
        Change { path: "src/board/server.py".into(), before: Some(b"x\n".to_vec()), after: None };
    assert_eq!(absent(&[removed], REPORT), "", "a package only taken away");
    let top = REPORT.replace("board.client", "exceptions");
    assert_eq!(absent(&[file("src/board/server.py")], &top), "", "a top level module");
    assert_eq!(absent(&[file("src/exceptions/base.py")], &top), "", "a module named as a folder");
    let other = "E   ImportError: cannot import name 'x' from 'board'\n";
    assert_eq!(absent(&[file("src/board/server.py")], other), "");
}
