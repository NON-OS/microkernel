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

//! A command that prints fast leaves the frame and the keys their turn: the
//! output a tick takes is bounded in rows or bytes and in time, and `seq`
//! at the prompt is a job a slice at a time. Read from the sources, since
//! programs and their clock are not on the host; the flood itself is run
//! in demo_screen_proofs (terminal_flood).

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_terminal/src/");

fn src(path: &str) -> String {
    std::fs::read_to_string(format!("{SRC}{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The body of `fn name` in `text`, up to the next line that closes one.
fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let end = text[at..].find("\n}\n").map_or(text.len(), |e| at + e);
    &text[at..end]
}

#[test]
fn a_program_s_output_is_bounded_a_tick_in_bytes_and_in_time() {
    let io = src("jobs/external_io.rs");
    assert!(io.contains("pub(super) const TICK_BUDGET: usize = 1024 * 1024;"));
    assert!(io.contains("pub(super) const TICK_MS: i64 = 20;"));
    let ext = src("jobs/external.rs");
    let step = body(&ext, "step_external");
    let reads = step.find("while taken < TICK_BUDGET {").expect("the byte bound");
    let clock =
        step.find("mk_uptime_ms().saturating_sub(start) >= TICK_MS").expect("the time bound");
    let after = step.find("let replies = out.take_replies();").expect("the loop's end");
    assert!(reads < clock && clock < after, "the clock is read inside the loop");
    assert!(step.contains("let (mut taken, mut reads, start) = (0, 0, mk_uptime_ms());"));
}

#[test]
fn seq_at_the_prompt_is_a_job_a_slice_a_tick() {
    let classify = src("jobs/classify_builtin.rs");
    let job = body(&classify, "builtin_job");
    assert!(job.contains("b\"seq\" => {") && job.contains("Verdict::Job(JobWork::Seq(job))"));
    let work = src("jobs/work_step.rs");
    assert!(work.contains("JobWork::Seq(job) => job.step_once(out),"));
    // A cancelled job ends before any variant is stepped: Ctrl+C ends it.
    let step = body(&work, "step");
    assert!(step.find("if job.cancel {").unwrap() < step.find("match &mut job.work {").unwrap());
    let seq = src("command/builtin/seq_job.rs");
    let once = body(&seq, "step_once");
    assert!(seq.contains("pub const SLICE_ROWS: usize = 4096;"));
    assert!(seq.contains("pub const SLICE_MS: i64 = 8;"));
    assert!(once.contains("let mut left = SLICE_ROWS;"));
    assert!(once.contains("if mk_uptime_ms().saturating_sub(start) >= SLICE_MS {"));
    // In a pipe or to a file the statement is not plain, and seq runs whole.
    let dispatch = src("jobs/classify.rs");
    let plain = body(&dispatch, "is_job_command");
    assert!(
        plain.find("if !is_plain(args) {").unwrap()
            < plain.find("builtin_job(state, args)").unwrap()
    );
}
