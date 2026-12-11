// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One assertion judged as the runInvoke of the run-spec-test.py judges it: what wasm
//! answered, read from its "Result:", "Error: [trap]" or "Error:" lines, held
//! to what the assertion wants (the log line saying which is that of text.rs).

use crate::text::captures;
use crate::value::{combine, normalize, parse_results, Typed};

/// What an assertion wants.
pub enum Want {
    /// assert_return: these values, none for an empty stack.
    Values(Vec<Typed>),
    /// assert_trap and assert_exhaustion: a trap with this text.
    Trap(String),
    /// action: anything but a crash, a timeout or no answer.
    Anything,
}

/// (actual, expected, passed). `output` is the text of the wasm, or the reason there
/// is none ("Crashed", "Timeout").
pub fn judge(output: Result<&str, &str>, want: &Want) -> (String, String, bool) {
    let mut forced = false;
    let mut actual_val = None;
    let mut actual = match output {
        Err(why) => {
            forced = true;
            format!("<{why}>")
        }
        Ok(out) => {
            let text = format!("\n{out}\n");
            let results = captures(&text, "Result: ", None);
            let traps = captures(&text, "Error: [trap] ", Some(" ("));
            let errors = captures(&text, "Error: ", None);
            if let (Some(first), Some(last)) = (results.first(), results.last()) {
                actual_val = Some(first.to_string());
                format!("result {last}")
            } else if let Some(last) = traps.last() {
                format!("trap {last}")
            } else if let Some(last) = errors.last() {
                format!("error {last}")
            } else {
                forced = true;
                "<No Result>".into()
            }
        }
    };
    if actual == "error no operation ()" {
        actual = "<Not Implemented>".into();
        forced = true;
    }
    let expect = match want {
        Want::Values(v) if v.is_empty() => "result <Empty Stack>".to_string(),
        Want::Values(v) => {
            if let Some(got) = actual_val.as_deref().and_then(parse_results) {
                actual = format!("result {}", combine(&normalize(&got)));
            }
            format!("result {}", combine(&normalize(v)))
        }
        Want::Trap(t) if t == "unreachable" => "trap unreachable executed".into(),
        Want::Trap(t) => format!("trap {t}"),
        Want::Anything => "<Anything>".into(),
    };
    let passed = actual == expect || (expect == "<Anything>" && !forced);
    (actual, expect, passed)
}
