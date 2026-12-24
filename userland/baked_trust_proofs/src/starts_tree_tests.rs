// NONOS Operating System (AGPL-3.0-or-later)
//! A row is held to one tool tree of its bundle, and to the names of every
//! other tree, which the literals scan no longer reads from the tree list.

use crate::starts_rule::{row_refusal, Row, Set, Signed, CEILING};

const LIMIT: u64 = 256 << 20;

#[test]
fn a_service_of_two_trees_or_a_name_of_another_tree_is_refused() {
    let row = Row {
        program: "clang",
        bundle: "llvm",
        end: Some(8192),
        span: Some(1 << 20),
        manifest: [7; 32],
    };
    let signed = Signed { hash: [7; 32], caps: Some(CEILING) };
    let set = |trees| Set {
        records: &[("llvm", 1 << 20)],
        trees,
        taken: &[],
        families: &[],
        limit: LIMIT,
    };
    let twice = [("tool.clang", Some("llvm")), ("tool.clang", Some("llvm"))];
    let refused = row_refusal(&row, Some(&signed), &set(&twice)).expect("refused");
    assert!(refused.contains("no one tree"), "{refused}");
    let child = [("tool.clang", Some("llvm")), ("tool.clang.0", None)];
    let refused = row_refusal(&row, Some(&signed), &set(&child)).expect("refused");
    assert!(refused.contains("tool.clang.0 is taken"), "{refused}");
    let own = [("tool.clang", Some("llvm")), ("tool.cc-test", None)];
    assert_eq!(row_refusal(&row, Some(&signed), &set(&own)), None);
}
