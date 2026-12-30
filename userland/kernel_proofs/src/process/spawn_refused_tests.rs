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

//! A spawn refused at any step leaves no half-made process. Before the pid
//! exists the spawn holds one name, the reply name, and a refusal gives it
//! back; once it exists, every step of `finish` ends the call on its own
//! refusal, the refusal tears the process down as an exit does, and each
//! thing a step took is given back by the teardown or the finalize that
//! follows it. Held here on the source as it ships, step by step, so a step
//! added to `finish` without its way back fails below.

const INSTALL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const TEARDOWN: &str = include_str!("../../../../src/process/exit/teardown.rs");
const FINALIZE: &str = include_str!("../../../../src/process/exit/finalize.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    &src[at..at + src[at..].find("\n}\n").expect("no end")]
}

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("no {what}"))
}

/// The lines of `src` that are code, not comment.
fn code(src: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_block = false;
    for line in src.lines() {
        let t = line.trim_start();
        if in_block {
            in_block = !t.contains("*/");
            continue;
        }
        if t.starts_with("/*") {
            in_block = !t.contains("*/");
            continue;
        }
        if !t.starts_with("//") {
            out.push(line);
        }
    }
    out
}

/// Each step of `finish` that takes something, and the call that gives it
/// back on a refusal: in the teardown (`end_record`), the names it releases
/// (`release_names`) or the finalize the teardown queues.
const GIVEN_BACK: &[(&str, &str)] = &[
    ("adopt_endpoint(params.reply_inbox, pid", "release_reply_name(reply.as_str(), pid)"),
    ("own_inboxes::register(pid", "nonos_inbox::unregister_for_pid(pid)"),
    ("own_inboxes::register_answers(pid", "nonos_inbox::unregister_for_pid(pid)"),
    ("load_elf_into_pid(", "address_space::lifecycle::release(&pcb)"),
    ("allocate_kernel_stack(pid)", "defer_kernel_stack_release(pid)"),
    ("allocate_user_stack(pid)", "address_space::lifecycle::release(&pcb)"),
    ("register_endpoint(params.name", "unregister_endpoints_for_pid(pid)"),
    ("add_to_run_queue(pid)", "remove_from_run_queue(pid)"),
];

#[test]
fn a_refusal_before_the_pid_gives_back_the_one_name_it_took() {
    let run = body(INSTALL, "pub(crate) fn spawn_measured(");
    let claim = at(run, "claim_reply_name(params.reply_inbox");
    let create = at(run, "create_installing(");
    for taker in ["adopt_endpoint", "register_inbox", "allocate_", "register_endpoint("] {
        assert!(!run[..create].contains(taker), "{taker} before the pid exists");
    }
    let claimed = claim + at(&run[claim..], ";\n") + 2;
    let between = &run[claimed..create];
    assert!(!between.contains('?') && !between.contains("return"), "a refusal keeps the name");
    let refused = &run[at(run, "Err(why) =>")..];
    let refused = &refused[..at(refused, "return Err(")];
    assert!(refused.contains("forget_reply(params.reply_inbox);"), "the name is given back");
    assert!(body(INSTALL, "fn forget_reply(").contains("release_reply_name(reply_inbox, 0)"));
}

#[test]
fn every_step_of_finish_ends_the_call_on_its_own_refusal() {
    let finish = code(body(INSTALL, "fn finish("));
    for line in &finish {
        let t = line.trim();
        assert!(!t.contains(".ok()") && !t.contains("unwrap") && !t.contains("if let Err"), "{t}");
        assert!(!t.starts_with("return Ok"), "a step past which finish answers success: {t}");
        // The clock page alone may be refused: a process runs without it.
        if t.starts_with("let _ =") {
            assert_eq!(t, "let _ = crate::sys::clock::page::map_into(asid);");
        }
    }
    assert_eq!(finish.last().map(|l| l.trim()), Some("Ok(())"), "success only at its end");
    let run = body(INSTALL, "pub(crate) fn spawn_measured(");
    let failed = &run[at(run, "match finish(")..];
    let failed = &failed[at(failed, "Err(e) =>")..at(failed, "Err(e)\n")];
    assert!(failed.contains("teardown(pid, SPAWN_FAILED, false);"), "a refused step tears down");
}

#[test]
fn the_teardown_and_its_finalize_give_back_each_thing_finish_takes() {
    let finish = body(INSTALL, "fn finish(");
    let end = body(TEARDOWN, "pub(super) fn end_record(");
    let release = body(FINALIZE, "pub(super) fn release_names(");
    let fin = body(FINALIZE, "pub(super) fn finalize_teardown(");
    assert!(end.contains("super::finalize::release_names(pid, pcb);"));
    assert!(end.contains("super::pending::enqueue(pid);"), "the finalize is queued");
    let back = [end, release, fin];
    for (step, undo) in GIVEN_BACK {
        assert!(finish.contains(step), "finish no longer takes {step}");
        assert!(back.iter().any(|b| b.contains(undo)), "{step}: nothing calls {undo}");
    }
}

#[test]
fn each_step_of_finish_that_takes_something_has_its_way_back_here() {
    let finish = code(body(INSTALL, "fn finish("));
    let takers = ["adopt_", "register", "allocate_", "load_elf", "add_to_run_queue"];
    for line in finish.iter().map(|l| l.trim()) {
        if takers.iter().any(|t| line.contains(t)) {
            assert!(
                GIVEN_BACK.iter().any(|(step, _)| line.contains(step)),
                "a step with no way back held here: {line}"
            );
        }
    }
}
