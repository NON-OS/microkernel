// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Assertions judged as runInvoke judges them.

use crate::text::log_line;
use crate::verdict::{judge, Want};

fn values(v: &[(&str, &str)]) -> Want {
    Want::Values(v.iter().map(|(t, x)| (t.to_string(), x.to_string())).collect())
}

#[test]
fn values_and_traps() {
    let ok = |out: &str, want: &Want| judge(Ok(out), want);
    assert!(ok("Result: 3:i32", &values(&[("i32", "3")])).2);
    assert_eq!(ok("Result: 4:i32", &values(&[("i32", "3")])).0, "result 4:i32");
    let f = ok("Result: 1065353216:f32", &values(&[("f32", "1065353216")]));
    assert_eq!((f.0.as_str(), f.2), ("result 1.0:f32", true));
    let nan = ok("Result: 4290772992:f32", &values(&[("f32", "nan:canonical")]));
    assert_eq!((nan.1.as_str(), nan.2), ("result nan:any:f32", true));
    assert!(ok("Result: <Empty Stack>", &values(&[])).2);
    let trap = ok(
        "Error: [trap] integer divide by zero (x)",
        &Want::Trap("integer divide by zero".into()),
    );
    assert!(trap.2);
    let unreachable =
        ok("Error: [trap] unreachable executed ()", &Want::Trap("unreachable".into()));
    assert!(unreachable.2);
    assert_eq!(
        ok("Error: function lookup failed", &Want::Anything).0,
        "error function lookup failed"
    );
    assert_eq!(ok("Error: no operation ()", &Want::Anything).0, "<Not Implemented>");
    assert!(!ok("Error: no operation ()", &Want::Anything).2);
}

#[test]
fn anything_but_a_crash() {
    assert!(judge(Ok("Result: 1:i32"), &Want::Anything).2);
    assert!(judge(Ok("Error: x"), &Want::Anything).2);
    assert_eq!(judge(Ok(""), &Want::Anything).0, "<No Result>");
    assert!(!judge(Ok(""), &Want::Anything).2);
    let crashed = judge(Err("Crashed"), &Want::Anything);
    assert_eq!((crashed.0.as_str(), crashed.2), ("<Crashed>", false));
}

#[test]
fn log_lines_as_spec_test_log() {
    let pass = judge(Ok("Result: 3:i32"), &values(&[("i32", "3")]));
    let line = log_line("i32.wast:10", "i32.0.wasm add(1, 2)", &pass);
    assert_eq!(line, "i32.wast:10\t|\ti32.0.wasm add(1, 2)\t=>\t\tOK: result 3:i32");
    let fail = judge(Ok("Result: 4:i32"), &values(&[("i32", "3")]));
    let line = log_line("i32.wast:10", "i32.0.wasm add(1, 2)", &fail);
    assert!(line.ends_with("\tFAIL: result 4:i32, should be: result 3:i32"), "{line}");
}
