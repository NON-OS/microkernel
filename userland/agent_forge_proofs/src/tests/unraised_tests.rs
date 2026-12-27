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

//! A pytest `raises` block that saw no error is told with the call inside
//! it and the asserts after it, as the sealed test makes them; nothing is
//! added for another failure or a line that is no `with`.

use agent_forge::forge::{new_project, unraised, Built};
use agent_forge::purse::HostKeyring;

use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const PATH: &str = "tests/sealed/test_num.py";
const TEST: &str = "import pytest\n\nfrom num import NumError, num\n\n\n\
def test_good():\n    assert num(\"12\") == 12\n\n\n\
def test_bad():\n    with pytest.raises(NumError) as e:\n        num(\"1.\")\n    \
assert e.value.position == 1\n    with pytest.raises(NumError):\n        num(\"x\")\n";
const REPORT: &str = "    def test_bad():\n>       with pytest.raises(NumError) as e:\n\
E       Failed: DID NOT RAISE <class 'num.NumError'>\n\ntests/sealed/test_num.py:11: Failed\n";
const TOLD: &str = "\nThe call that did not raise, as the sealed test makes it:\n\
tests/sealed/test_num.py line 11:\n    with pytest.raises(NumError) as e:\n        num(\"1.\")\n\
\x20   assert e.value.position == 1\n\n";

fn sealed() -> Vec<(String, String)> {
    vec![(PATH.to_string(), TEST.to_string())]
}

#[test]
fn the_call_inside_the_block_is_quoted_with_its_asserts() {
    assert_eq!(unraised(&sealed(), &format!("{REPORT}{REPORT}")), TOLD);
    let second = REPORT.replace(":11:", ":14:");
    let told = unraised(&sealed(), &second);
    assert!(told.ends_with("line 14:\n    with pytest.raises(NumError):\n        num(\"x\")\n\n"));
}

#[test]
fn nothing_is_added_for_another_failure_or_line() {
    assert_eq!(unraised(&sealed(), &REPORT.replace("DID NOT RAISE", "assert 1 == 2")), "");
    assert_eq!(unraised(&sealed(), &REPORT.replace(":11:", ":12:")), "", "no with");
    assert_eq!(unraised(&sealed(), &REPORT.replace(":11:", ":99:")), "", "beyond the test");
    assert_eq!(unraised(&sealed(), &REPORT.replace(":11:", ":0:")), "");
    let other = vec![("tests/sealed/other.py".to_string(), TEST.to_string())];
    assert_eq!(unraised(&other, REPORT), "", "another file");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_whose_code_did_not_raise_is_shown_the_call() {
    let s = Scratch::new("unraised");
    let folder = s.path().join("num");
    let file = |path: &str, text: &str| format!("FILE: {path}\n```\n{text}```\n");
    let spec = format!("{}{}", file("SPEC.md", "num(s) is int(s) or NumError\n"), file(PATH, TEST));
    let plan = format!("task num the module\nwrites num src\nproves num {PATH}\n");
    let head = "class NumError(ValueError):\n    def __init__(self, position):\n        \
                super().__init__(position)\n        self.position = position\n\n\n";
    let lax = file("src/num.py", &format!("{head}def num(s):\n    return int(float(s))\n"));
    let strict = "def num(s):\n    if not s.isdigit():\n        \
                  raise NumError(next(i for i, c in enumerate(s) if not c.isdigit()))\n    \
                  return int(s)\n";
    let strict = file("src/num.py", &format!("{head}{strict}"));
    let mut engine = Script::default().answer("planner", &spec).answer("planner", &plan);
    engine = engine.answer("coder", &lax).answer("coder", &strict).answer("reviewer", APPROVE);
    let order = ("In Python, write src/num.py with num(s)", folder.as_path());
    let keyring = &mut HostKeyring::default();
    let built = new_project(&mut engine, keyring, &config(false), order, KEY, &mut |_| true);
    assert!(matches!(built, Ok(Some(Built::Ran { ref outcome, .. })) if outcome.shipped));
    let told = &engine.shown("coder")[1];
    assert!(told.contains(TOLD.trim_end()), "{told}");
}
