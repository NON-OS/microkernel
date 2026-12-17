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

//! Where the kernel meets the named start. `MkProcSpawn` sends the named
//! bit, on any word beside it, to its own arm before it reads the routes or
//! any other field (proc_spawn/form.rs, mod.rs, named.rs). On a release
//! kernel that arm is EPERM before it reads anything; on a development
//! kernel it asks the rule in its order (C1 of the go run page of ADR
//! 0006), reads the name and the root only past the gate, and starts the
//! child from the bytes of the pack. No other kernel path asks the rule,
//! and none can ask it on a route the build did not grant.

use super::{at, body, lines_with};
use crate::security::local_build::named_word::NAMED_FORM;

use super::form::{routes_word, NamedForm, NO_GRANT, RELEASE_FORM, TOOL_FORM};

const SPAWN_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs");
const NAMED: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/named.rs");
const ROOT: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/mod.rs");
const RULE: &str = include_str!("../../../../../src/security/local_build/named_rule.rs");

#[test]
fn the_named_bit_ends_the_routes_word_on_any_word() {
    let highs = (11..32).map(|b| 1u32 << b);
    for r in (0..1u32 << 12).chain(highs).chain([u32::MAX]) {
        let word = if r & TOOL_FORM != 0 { NO_GRANT } else { 0 };
        let want = if r & NAMED_FORM != 0 {
            Err(NamedForm)
        } else {
            Ok(r & !(RELEASE_FORM | TOOL_FORM | word))
        };
        assert_eq!(routes_word(r), want, "{r:#x}");
        assert_eq!(routes_word(r | NAMED_FORM), Err(NamedForm), "{r:#x}");
    }
}

#[test]
fn mk_proc_spawn_sends_the_named_bit_to_its_arm_before_any_other_refusal() {
    let run = body(SPAWN_CALL, "fn run(");
    let named = at(run, "Err(form) => return named::start(&req, form),");
    assert_eq!(run.matches("routes_word(").count(), 1);
    assert!(at(run, "read_user_value(req_ptr)") < named);
    for later in ["return Err(ERRNO_INVAL)", "tool_form(", "check(form", "hold(&[", "read_blob("] {
        assert!(named < at(run, later), "{later} comes before the named bit");
    }
}

#[test]
fn a_release_kernel_answers_the_named_form_eperm_unread() {
    let release = "#[cfg(not(feature = \"nonos-dev-attest\"))]\npub(super) fn start(";
    let arm = body(NAMED, release);
    assert!(arm.contains("Err(refusal(Refusal::Perm, "), "{arm}");
    for never in ["read_blob", "hold(", "gate(", "spawn_tool_child"] {
        assert!(!arm.contains(never), "{never}");
    }
    let line = body(NAMED, "fn refusal(");
    assert!(line.contains("[CAP-DENY] proc spawn: pid={pid} named form refused"));
    assert!(RULE.contains("pub const GRANTED: bool = cfg!(feature = \"nonos-dev-attest\");"));
}

#[test]
fn only_the_named_arm_reads_the_rule() {
    let mut sites = lines_with("named_rule");
    sites.extend(lines_with("named_pack"));
    sites.extend(lines_with("named_word"));
    sites.extend(lines_with("NAMED_FORM"));
    let bit = "    if reserved & crate::security::local_build::named_word::NAMED_FORM != 0 {";
    let bound = "const _: () = assert!(named_word::ROOT_MAX <= admit::UNHELD_MAX);";
    let uses = "use crate::security::local_build::{named_word, tool_admit as admit, tool_again};";
    for (file, line) in &sites {
        let own = file.starts_with("security/local_build/named_");
        let root = ["named_pack", "named_rule", "named_word"].map(|m| format!("pub mod {m};"));
        let form = file == "syscall/microkernel/proc_spawn/form.rs" && line == bit;
        let tool =
            file == "syscall/microkernel/proc_spawn/tool.rs" && [bound, uses].contains(&&**line);
        let arm = file == "syscall/microkernel/proc_spawn/named.rs";
        assert!(own || root.contains(line) || form || tool || arm, "{file}: {line}");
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

#[test]
fn the_root_of_proc_spawn_holds_its_modules_alone() {
    for l in ROOT.lines().filter(|l| !l.is_empty() && !l.starts_with("//")) {
        assert!(l.starts_with("mod ") || l.starts_with("pub use "), "{l}");
    }
    assert!(ROOT.contains("pub use call::sys_proc_spawn;"));
}
