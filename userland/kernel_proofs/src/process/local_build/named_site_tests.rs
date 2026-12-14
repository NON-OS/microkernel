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

//! Where the kernel meets the named start. `MkProcSpawn` answers the named
//! bit EPERM, on any word beside it, before it reads the routes or any
//! other field (proc_spawn/form.rs, tool.rs), so the start rule stays first
//! (C1 of the go run page of ADR 0006). No kernel path asks the rule yet,
//! and none can ask it on a granted route: `ROUTE` is the one a kernel build
//! can name.

use super::{at, body, lines_with};
use crate::security::local_build::named_word::NAMED_FORM;

use super::form::{routes_word, NamedForm, RELEASE_FORM, TOOL_FORM};

const SPAWN_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/mod.rs");
const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const TOOL_BOUND: [&str; 2] = [
    "use crate::security::local_build::{named_word, tool_admit as admit, tool_again};",
    "const _: () = assert!(named_word::ROOT_MAX <= admit::UNHELD_MAX);",
];
const RULE: &str = include_str!("../../../../../src/security/local_build/named_rule.rs");

#[test]
fn the_named_bit_ends_the_routes_word_on_any_word() {
    let highs = (11..32).map(|b| 1u32 << b);
    for r in (0..1u32 << 12).chain(highs).chain([u32::MAX]) {
        let want =
            if r & NAMED_FORM != 0 { Err(NamedForm) } else { Ok(r & !(RELEASE_FORM | TOOL_FORM)) };
        assert_eq!(routes_word(r), want, "{r:#x}");
        assert_eq!(routes_word(r | NAMED_FORM), Err(NamedForm), "{r:#x}");
    }
}

#[test]
fn mk_proc_spawn_answers_the_named_bit_eperm_before_any_other_refusal() {
    let run = body(SPAWN_CALL, "fn run(");
    let named = at(run, "routes_word(req.reserved).map_err(tool::named)?,");
    assert_eq!(run.matches("routes_word(").count(), 1);
    assert!(at(run, "read_user_value(req_ptr)") < named);
    for later in ["return Err(ERRNO_INVAL)", "tool_form(", "check(form", "hold(&[", "read_blob("] {
        assert!(named < at(run, later), "{later} comes before the named bit");
    }
    let arm = body(TOOL, "pub(super) fn named(");
    assert!(arm.contains("[CAP-DENY] proc spawn: pid={caller} named form, not admitted yet"));
    assert!(arm.trim_end().ends_with("ERRNO_PERM"));
}

#[test]
fn no_kernel_path_reads_the_rule_yet() {
    let mut sites = lines_with("named_rule");
    sites.extend(lines_with("named_pack"));
    sites.extend(lines_with("named_word"));
    sites.extend(lines_with("NAMED_FORM"));
    let bit = "    if reserved & crate::security::local_build::named_word::NAMED_FORM != 0 {";
    for (file, line) in &sites {
        let own = file.starts_with("security/local_build/named_");
        let root = ["named_pack", "named_rule", "named_word"].map(|m| format!("pub mod {m};"));
        let form = file == "syscall/microkernel/proc_spawn/form.rs" && line == bit;
        // The arm of the tool form asserts the root bound of the named word.
        let tool =
            file == "syscall/microkernel/proc_spawn/tool.rs" && TOOL_BOUND.contains(&&**line);
        assert!(own || root.contains(line) || form || tool, "{file}: {line}");
    }
}

#[test]
fn only_a_test_build_holds_a_granted_route() {
    // The field is private and every route outside the rule is ROUTE.
    assert!(RULE.contains("pub struct Route {\n    granted: bool,\n}"));
    assert!(RULE.contains("pub const ROUTE: Route = Route { granted: GRANTED };"));
    assert!(
        RULE.contains("#[cfg(test)]\npub const GRANTED_ROUTE: Route = Route { granted: true };")
    );
    assert_eq!(RULE.matches("Route { granted:").count(), 2);
    for f in RULE.lines().filter(|l| l.starts_with("pub fn ")) {
        assert!(!f.contains("bool"), "a pub fn takes the grant: {f}");
    }
    for (file, _) in lines_with("GRANTED_ROUTE") {
        assert_eq!(file, "security/local_build/named_rule.rs");
    }
}
