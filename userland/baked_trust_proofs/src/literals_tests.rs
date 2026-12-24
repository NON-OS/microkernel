// NONOS Operating System (AGPL-3.0-or-later)
//! The literals scan reads a source as the compiler does, so no quote in a
//! comment, char, escape or raw string hides a name or makes one up.

use crate::names::literals;

#[test]
fn quotes_that_open_no_string_shift_nothing() {
    let src = "let q = '\"'; let n = \"tool.a\";\n// a \" in a comment\nlet m = \"tool.b\";";
    assert_eq!(literals(src), ["tool.a", "tool.b"]);
    let esc = "\"say \\\"x\\\" then\" \"tool.c\" '\\'' \"tool.d\" '\\u{22}' \"tool.e\"";
    assert_eq!(literals(esc), ["tool.c", "tool.d", "tool.e"]);
}

#[test]
fn raw_strings_and_strings_over_lines_are_read_whole() {
    let src = "r#\"tool.raw\"# r#\"a \" b\"# \"tool.\nsplit\" \"tool.f\" br\"tool.g\"";
    assert_eq!(literals(src), ["tool.raw", "tool.f", "tool.g"]);
    let lifetime = "fn f<'a>(x: &'a str) -> &'a str { \"tool.h\" } /* \"no\" */ \"tool.i\"";
    assert_eq!(literals(lifetime), ["tool.h", "tool.i"]);
    assert_eq!(literals("\"tool.open"), ["tool.open"]);
    assert_eq!(literals("'é' \"tool.j\""), ["tool.j"]);
    let bytes =
        "br#\"a \" b\"# cr\"c\\\" \"tool.k\" /* a /* \"no\" */ \" */ \"tool.l\" xr\"tool.m\"";
    assert_eq!(literals(bytes), ["tool.k", "tool.l", "tool.m"]);
}

#[test]
fn the_sources_build_no_name_out_of_pieces() {
    // A name made by format! or concat! is one the scan cannot see.
    let tree = std::path::Path::new("../..");
    for dir in ["src/userspace", "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load"] {
        let mut stack = vec![tree.join(dir)];
        while let Some(p) = stack.pop() {
            if p.is_dir() {
                stack.extend(std::fs::read_dir(&p).expect("dir").map(|e| e.expect("entry").path()));
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).expect("source");
                for piece in ["!(\"tool.", "!(\"endpoint.", "!(\"systems.nonos."] {
                    assert!(!text.contains(piece), "{}: a name built by a macro", p.display());
                }
            }
        }
    }
}
