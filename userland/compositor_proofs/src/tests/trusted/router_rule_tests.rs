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

//! The pointer and idleness answer only the input router: OP_CURSOR_UPDATE
//! and OP_IDLE_BLANK from any other sender, or from anyone while no router
//! is registered, are refused (NKA-2026-133).

use crate::state::router_rule::{admits, ROUTER};

#[test]
fn only_the_router_s_pid_is_admitted() {
    let pids = [0u32, 1, 7, 40, 41, u32::MAX];
    for router in core::iter::once(None).chain(pids.map(Some)) {
        for sender in pids {
            let want = sender != 0 && router == Some(sender);
            assert_eq!(admits(sender, router), want, "{sender} {router:?}");
        }
    }
    assert_eq!(ROUTER, b"input_router");
}

#[test]
fn both_handlers_ask_before_they_touch_the_canvas() {
    let cursor = include_str!("../../../../compositor/src/server/handlers/cursor_update.rs");
    let at = |s: &str| cursor.find(s).unwrap_or(usize::MAX);
    assert!(at("if !admits(sender_pid, router_pid())") < at("E_PERM, tx)"));
    assert!(at("E_PERM, tx)") < at("ctx.cursor.update("));
    let blank = include_str!("../../../../compositor/src/server/handlers/idle_blank.rs");
    let at = |s: &str| blank.find(s).unwrap_or(usize::MAX);
    assert!(at("if !admits(sender, router_pid())") < at("ctx.dark_for.idle = blank"));
}

/// The posted time a pointer move carries is read for the frame trace and
/// nothing else: no schedule, pacing or drop of input may turn on it. Every
/// line of the compositor that names it is one of these.
#[test]
fn the_posted_time_feeds_the_frame_trace_alone() {
    let allowed = [
        ("requests/pointer.rs", "pub posted_ms: u32,"),
        (
            "requests/pointer.rs",
            "let [x, y, visible, posted_ms, lo, hi] = words::<6, CURSOR_UPDATE_V2_LEN>(body)?;",
        ),
        (
            "requests/pointer.rs",
            "return Some(Cursor { x, y, visible: visible != 0, posted_ms, posted_ticks });",
        ),
        (
            "requests/pointer.rs",
            "let [x, y, visible, posted_ms] = words::<4, CURSOR_UPDATE_REQ_LEN>(body)?;",
        ),
        (
            "requests/pointer.rs",
            "Some(Cursor { x, y, visible: visible != 0, posted_ms, posted_ticks: 0 })",
        ),
        ("server/handlers/cursor_update.rs", "if c.posted_ms != 0 {"),
        ("server/handlers/cursor_update.rs", "ctx.trace.input(c.posted_ms, c.posted_ticks);"),
        (
            "frame_pacer/trace/tracer.rs",
            "pub fn input(&mut self, posted_ms: u32, posted_ticks: u64) {",
        ),
        ("frame_pacer/trace/tracer.rs", "self.posted = Some((posted_ms, posted_ticks));"),
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../compositor/src");
    let mut found = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("the compositor's sources") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let rel =
                path.strip_prefix(&root).expect("under src").to_string_lossy().replace('\\', "/");
            for line in text
                .lines()
                .filter(|l| l.contains("posted_ms") && !l.trim_start().starts_with("//"))
            {
                found.push((rel.clone(), line.trim().to_string()));
            }
        }
    }
    for (file, line) in &found {
        assert!(allowed.iter().any(|(f, l)| f == file && l == line), "{file}: {line}");
    }
    assert_eq!(found.len(), allowed.len(), "every use named: {found:?}");
}
