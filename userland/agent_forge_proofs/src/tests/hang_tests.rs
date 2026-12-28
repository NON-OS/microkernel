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
//! A pytest test that runs past its time has the stack of each thread
//! printed, so the next attempt is told where its code waits: the call each
//! thread waits in and its frames outside the library, each thread written
//! `0x?`. Benchmark project 44-line-server hung on five attempts and was
//! told only that the test ran out of time.

use agent_forge::check::quiet;

use super::build_tests::tested;

const HANG: &str = "import threading\n\ndef serve():\n    threading.Event().wait()\n\n\
    def test_hang():\n    t = threading.Thread(target=serve, daemon=True)\n    t.start()\n    \
    t.join(22)\n    assert not t.is_alive()\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_test_past_its_time_is_told_where_each_thread_waits() {
    let (o, _) = tested("test_hang.py", HANG);
    assert!(!o.passed && o.output.contains("Timeout (0:00:20)!"), "{}", o.output);
    let told = quiet(&o.output);
    for kept in ["Thread 0x? ", " (most recent call first):", "test_hang.py\", line 4 in serve"] {
        assert!(told.contains(kept), "{kept} is kept: {told}");
    }
    assert!(told.contains("test_hang.py\", line 9 in test_hang"), "{told}");
    assert!(told.contains("threading.py\", line") && told.contains(" in wait\n"), "{told}");
    for left in ["pluggy/_callers", "<frozen", "_bootstrap_inner", "Thread 0x0"] {
        assert!(!told.contains(left), "{left} is left out: {told}");
    }
}

#[test]
fn each_stack_keeps_its_waiting_call_and_its_own_frames() {
    let dump = "Timeout (0:00:20)!\nThread 0x00007fb2b0d5e6c0 (most recent call first):\n  \
        File \"/usr/lib/python3.12/socket.py\", line 295 in accept\n  \
        File \"/tmp/wt/src/srv.py\", line 7 in serve\n  \
        File \"/usr/lib/python3.12/threading.py\", line 995 in run\n\n\
        Current thread 0x7f01 (most recent call first):\n  \
        File \"/tmp/wt/src/srv.py\", line 9 in main\n  \
        File \"<frozen runpy>\", line 88 in _run_code\n";
    let want = "Timeout (0:00:20)!\nThread 0x? (most recent call first):\n  \
        File \"/usr/lib/python3.12/socket.py\", line 295 in accept\n  \
        File \"/tmp/wt/src/srv.py\", line 7 in serve\n\n\
        Current thread 0x? (most recent call first):\n  \
        File \"/tmp/wt/src/srv.py\", line 9 in main\n";
    assert_eq!(quiet(dump), want);
}
