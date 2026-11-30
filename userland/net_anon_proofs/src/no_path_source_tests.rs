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
//! The manager, read as source: a join that drew no path waits before the
//! next fetch, a caller hears E_NO_PATH while it waits, and reason 7 is set by
//! a failed join and cleared by the first drawn path.

fn source(file: &str) -> String {
    let path = format!("{}/../capsule_net_anon/src/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

/// The body of the function `name` in `src`.
fn body(src: &str, name: &str) -> String {
    let at = &src[src.find(name).unwrap_or_else(|| panic!("{name}"))..];
    at[..at.find("\n}\n").unwrap()].to_string()
}

/* What the selftest met: every join drew no path, and each one refetched the
 * whole directory on the very next turn. */
#[test]
fn a_join_that_draws_no_path_waits_before_the_next_fetch() {
    let (join, refresh) = (source("manager/dir_join.rs"), source("manager/dir_refresh.rs"));
    let no_path = body(&join, "fn no_path(");
    assert!(no_path.contains("state.retry_after = now.saturating_add(wait);"));
    assert!(no_path.contains("state.bootstrap = Bootstrap::Anchored;"));
    // Both ends of a whole join that drew nothing go through it.
    assert_eq!(
        join.matches("no_path(state, ").count() + refresh.matches("no_path(state, ").count(),
        2
    );
    // The wait is honoured: nothing advances the bootstrap before it ends.
    let tick = source("manager/dir_tick.rs");
    assert!(tick.contains("if now < state.retry_after {\n        return;\n    }"));
}

/* While that wait runs, a caller is told there is no path, which it takes as
 * final, not "no directory yet", which it asks again each second. */
#[test]
fn a_caller_hears_no_path_while_the_wait_runs() {
    let open = source("server/handlers/opened.rs");
    assert!(
        open.contains("return Some(if state.no_path > 0 { E_NO_PATH } else { E_NO_DIRECTORY });")
    );
}

/* Reason 7, no-path: set by a failed join, cleared by the first consensus
 * that draws a path whatever deadline has passed; both ways a directory
 * becomes Ready, a cold join and a refresh, clear it. */
#[test]
fn the_no_path_reason_is_set_by_a_failed_join_and_cleared_by_a_drawn_path() {
    let (join, refresh) = (source("manager/dir_join.rs"), source("manager/dir_refresh.rs"));
    assert!(body(&join, "fn no_path(").contains("state.last = Some(Why::NoPath);"));
    let drew = body(&source("manager/dir_ready.rs"), "fn drew_a_path(");
    assert!(drew.contains("state.no_path = 0;"));
    assert!(
        drew.contains("if state.last == Some(Why::NoPath) {\n        state.last = None;\n    }")
    );
    let calls = join.matches("drew_a_path(state, now);").count()
        + refresh.matches("drew_a_path(state, now);").count();
    assert_eq!(calls, 2);
    assert!(!join.contains("state.no_path = 0;") && !refresh.contains("state.no_path = 0;"));
}
