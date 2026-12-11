// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root for `userland/agent_graph/src/rules/`, the rules the
//! forge runs for every write a coder makes and every merge, and `state.rs`,
//! the moves a task may make, which the replay holds every log to. The forwarding
//! functions exist because a Charon entry point names a crate-root item; they
//! add no logic, and the refinement proves each one is its function.

extern crate alloc;

#[path = "../../../../../userland/agent_graph/src/rules/mod.rs"]
pub mod rules;

#[path = "../../../../../userland/agent_graph/src/state.rs"]
pub mod state;

pub fn under(path: &[u8], folder: &[u8]) -> bool {
    rules::under(path, folder)
}

pub fn under_any(path: &[u8], sealed: &[Vec<u8>]) -> bool {
    rules::under_any(path, sealed)
}

pub fn write_allowed(box_allows: bool, path: &[u8], sealed: &[Vec<u8>]) -> bool {
    rules::write_allowed(box_allows, path, sealed)
}

pub fn bound_green(proves: &[bool], before: &[bool], now: &[bool]) -> bool {
    rules::bound_green(proves, before, now)
}

pub fn may_merge(proves: &[bool], before: &[bool], now: &[bool], approved: bool) -> bool {
    rules::may_merge(proves, before, now, approved)
}

pub fn may_move(from: state::State, to: state::State) -> bool {
    from.may_move(to)
}

pub fn is_final(s: state::State) -> bool {
    s.is_final()
}

pub fn same(a: &[u8; 32], b: &[u8; 32]) -> bool {
    rules::same(a, b)
}

pub fn repeats(bases: &[[u8; 32]], diffs: &[[u8; 32]], base: &[u8; 32], diff: &[u8; 32]) -> bool {
    rules::repeats(bases, diffs, base, diff)
}

pub fn loop_ended(repeats: u8) -> bool {
    rules::loop_ended(repeats)
}

pub fn rewind_allowed(base: &[u8; 32], tree: &[u8; 32], cause_shown: bool) -> bool {
    rules::rewind_allowed(base, tree, cause_shown)
}

pub fn folder_clear(folder: &[u8], sealed: &[Vec<u8>]) -> bool {
    rules::folder_clear(folder, sealed)
}
