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

//! A report is told without the ports its servers were given and the times
//! a server logged: two runs whose tests got other free ports are told the
//! same report. A number that only looks like a port, a port below 1024 and
//! a bracket that holds no time are kept.

use agent_forge::check::{failures, ported, Outcome};

/// What 41-kv-store was told in attempt three of a run, cut down.
const REPORT: &str = "srv = 39657\n\
    tests/sealed/test_kv_store.py:23: in raw\n        port       = 39657\n\
    127.0.0.1 - - [15/Dec/2026 14:55:40] \"GET /kv/color HTTP/1.1\" 404 -\n\
    Exception occurred during processing of request from ('127.0.0.1', 57252)\n\
    base = ('http://127.0.0.1:34473', 34473)\n";

#[test]
fn the_ports_and_the_logged_times_are_masked() {
    let want = "srv = <port>\n\
        tests/sealed/test_kv_store.py:23: in raw\n        port       = <port>\n\
        127.0.0.1 - - [<time>] \"GET /kv/color HTTP/1.1\" 404 -\n\
        Exception occurred during processing of request from ('127.0.0.1', <port>)\n\
        base = ('http://localhost:<port>', <port>)\n";
    let report = REPORT.replace("http://127.0.0.1:", "http://localhost:");
    assert_eq!(ported(&report), want);
    let other = report.replace("39657", "42881").replace("14:55:40", "09:01:02");
    assert_eq!(ported(&other), want, "another run is told the same");
    assert_eq!(ported("GET 127.0.0.1:40002/x 40002\n"), "GET 127.0.0.1:<port>/x <port>\n");
    let keyed = "s = {'port': 40171, 'stop': f}\nj = {\"port\": 40172}\n40171 40172\n";
    let want = "s = {'port': <port>, 'stop': f}\nj = {\"port\": <port>}\n<port> <port>\n";
    assert_eq!(ported(keyed), want);
    let unended = "('localhost', 40001) gave 40001";
    assert_eq!(ported(unended), "('localhost', <port>) gave <port>");
    let outcome = Outcome {
        path: "tests/sealed/test_kv_store.py".into(),
        passed: false,
        ran: true,
        output: REPORT.into(),
        ms: 1,
        build: None,
    };
    let told = failures(&[outcome]);
    assert!(told.contains("srv = <port>\n") && told.contains("[<time>]"), "{told}");
}

#[test]
fn a_number_that_is_no_port_is_kept() {
    for text in [
        "assert total == 39657\n",
        "port = 80\nlisten 127.0.0.1:443 at 80\n",
        "srv = 39657\nport = abc39657\nsupport = 39657x\n",
        "port = 39657\nid = 139657, v1.39657, x_39657, a39657\n",
        "port = 70000\nn = 70000\n",
        "[15/Dec/2026 14:55:4] [1/Dec/2026 14:55:40] [15/dec/2026 14:55:40]\n",
        "[1a/Dec/2026 14:55:40]\n",
        "[15/DEC/2026 14:55:40] [15-Dec/2026 14:55:40] [15/Dec/2026 14:55:40\n",
    ] {
        let kept = text.replace("port = 39657\n", "");
        let said = ported(text);
        assert!(said.ends_with(&kept) || said == text, "{text}\n{said}");
        assert!(!said.contains("<time>"), "{said}");
    }
    let named = ported("port = 39657\nid = 139657, v1.39657, x_39657, a39657\n");
    assert_eq!(named, "port = <port>\nid = 139657, v1.39657, x_39657, a39657\n");
    assert_eq!(ported("support = 39657x\n"), "support = 39657x\n");
}
