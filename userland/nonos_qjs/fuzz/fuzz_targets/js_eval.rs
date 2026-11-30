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

//! Any script a page could carry, run in a fresh engine with the browser's
//! own heap and stack limits (capsule_browser/src/browser/qjs_run.rs) and a
//! shorter time budget, so a run spends its time on many scripts rather
//! than one loop. The engine must come back from every script: its answer
//! or an exception as text, never a fault the sanitizer sees.

#![no_main]

use std::sync::OnceLock;
use std::time::Instant;

use libfuzzer_sys::fuzz_target;
use nonos_qjs::{Engine, Limits};

static START: OnceLock<Instant> = OnceLock::new();

extern "C" fn clock() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

extern "C" fn wall() -> i64 {
    1_767_225_600_000 + clock() as i64
}

/// The browser's SCRIPT_HEAP and SCRIPT_STACK.
const HEAP: usize = 32 * 1024 * 1024;
const STACK: usize = 1024 * 1024;
const BUDGET_MS: u64 = 200;

fuzz_target!(|data: &[u8]| {
    let Ok(code) = core::str::from_utf8(data) else { return };
    let limits = Limits { memory: HEAP, stack: STACK, budget_ms: BUDGET_MS, clock, wall };
    let Some(e) = Engine::with_limits(limits) else { return };
    let _ = e.eval(code);
    let _ = e.flush_timers(clock() + 60_000);
    let _ = e.take_stop();
});
