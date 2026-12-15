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

//! A call in a pytest `raises` block that raised another error than the
//! block wants names the error wanted, the call, the error raised and the
//! line of the code it left from; the same error, a block that did not
//! raise, a call outside a `raises` block or a tuple of errors says nothing.

use agent_forge::forge::{red, Applied};

/// What 41-kv-store was told in attempt six of a run, cut down.
const REPORT: &str = "    def test_client_errors_and_keys(srv):\n        \
    c = KVClient(f\"http://127.0.0.1:{srv}\")\n        with pytest.raises(KeyError, match=\"missing\"):\n            c.put(\"a\", 1)\n\n\
    >           c.get(\"missing\")\n\nc          = <kvstore.client.KVClient object at 0x?>\n\n\
    tests/sealed/test_kv_store.py:70: \n_ _ _ _\nsrc/kvstore/client.py:9: in get\n    return self.call(key)\nsrc/kvstore/client.py:14: in call\n    \
    response.raise_for_status()\n        key        = 'missing'\n_ _ _ _\n\
    /usr/local/lib/python3.13/site-packages/requests/models.py:1160: in raise_for_status\n    \
    check()\n\
    >           raise HTTPError(http_error_msg, response=self)\n\
    E           requests.exceptions.HTTPError: 404 Client Error: Not Found for url: \
    http://127.0.0.1:57693/kv/missing\n\
    /usr/local/lib/python3.13/site-packages/requests/models.py:1167: HTTPError\n";

/// What the note opens with for the report.
const NAMED: &str = "The test wants KeyError raised by `c.get(\"missing\")`";

fn told(report: &str) -> String {
    red(&[], &Applied::default(), "", report, None)
}

#[test]
fn the_error_wanted_and_the_line_it_left_from_are_named() {
    let said = told(REPORT);
    assert!(said.contains(NAMED), "{said}");
    let want = "the code raised requests.exceptions.HTTPError instead, at \
                src/kvstore/client.py line 14 in call: `response.raise_for_status()`.";
    assert!(said.contains(want), "{said}");
    let head = REPORT.split("E   ").next().unwrap_or_default();
    let bare = told(&format!("{head}E   OSError\n"));
    assert!(bare.contains("the code raised OSError instead"), "{bare}");
    let helper = "tests/sealed/test_kv_store.py:20: in fetch\n<frozen os>:7: in get\n";
    let nowhere =
        told(&REPORT.replace("src/kvstore/client.py:", "src/kvstore/client.txt:").replace(
            "/usr/local/lib/python3.13/site-packages/requests/models.py:1160: in raise_for_status",
            helper,
        ));
    assert!(nowhere.contains("HTTPError instead. Catch"), "{nowhere}");
}

#[test]
fn the_same_error_no_raise_no_block_or_a_tuple_says_nothing() {
    for report in [
        REPORT.replace("raises(KeyError,", "raises(HTTPError,"),
        REPORT.replace("E   ", "E   Failed: DID NOT RAISE\n").replace("HTTPError:", "x"),
        REPORT.replace("with pytest.raises(KeyError, match=\"missing\"):", "if True:"),
        REPORT.replace("raises(KeyError,", "raises((KeyError, OSError),"),
        REPORT.replace("raises(KeyError,", "raises(,"),
        format!("{}E\nE   assert len(c) == 2\n", REPORT.split("E   ").next().unwrap_or_default()),
        REPORT.replace(
            "\"missing\"):\n",
            "\"missing\"):\n            c.get(\"gone\")\n        c.put(\"b\", 2)\n",
        ),
    ] {
        assert!(!told(&report).contains("The test wants"), "{report}");
    }
}
