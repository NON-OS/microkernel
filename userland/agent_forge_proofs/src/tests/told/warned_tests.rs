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

//! The warnings pytest prints are told before its failures, so a long run
//! of them is what the end that is kept leaves out, not the failure.

use agent_forge::check::{failures, Outcome};

fn told(output: String) -> String {
    let path = "tests/sealed/test_calc_rpc.py".into();
    failures(&[Outcome { path, passed: false, ran: true, output, ms: 1, build: None }])
}

/// A thread traceback pytest prints as a warning, as in 47-calc-rpc.
const THREAD: &str = "  Traceback (most recent call last):\n    \
    File \"/tmp/wt/src/calcrpc/server.py\", line 60, in server_thread\n  \
    OSError: [Errno 22] Invalid argument\n";

fn output(warnings: usize) -> String {
    format!(
        "=================================== FAILURES ===================================\n\
         E   Failed: DID NOT RAISE RPCError\n\
         ============================= warnings summary =============================\n\
         {}-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html\n\
         =========================== short test summary info ============================\n\
         FAILED tests/sealed/test_calc_rpc.py::test_client_errors - Failed: DID NOT RAISE\n",
        THREAD.repeat(warnings)
    )
}

#[test]
fn the_failure_is_kept_when_the_warnings_are_long() {
    let said = told(output(40));
    assert!(said.contains("E   Failed: DID NOT RAISE RPCError"), "{said}");
    assert!(said.contains("FAILED tests/sealed/test_calc_rpc.py::test_client_errors"));
}

#[test]
fn short_warnings_are_kept_ahead_of_the_failures() {
    let said = told(output(1));
    let warned = said.find("warnings summary").unwrap_or(usize::MAX);
    let failed = said.find("= FAILURES =").unwrap_or(0);
    assert!(warned < failed && said.contains("OSError: [Errno 22]"), "{said}");
    assert!(said.find("-- Docs:").is_some_and(|d| d < failed), "{said}");
    let plain = told("E   assert 1 == 2\n".to_string());
    assert_eq!(plain, "FAILED tests/sealed/test_calc_rpc.py\nE   assert 1 == 2\n\n");
}
