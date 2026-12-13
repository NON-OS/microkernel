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
//! A name a written file uses that another written file defines at its top
//! level, and the first does not import, is named to the next attempt with
//! the import that joins them; a name defined nowhere written, one the file
//! imports, one defined only indented, and a report with no such error say
//! nothing.

use agent_forge::forge::{red, unimported, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 33-txnstore wrote in attempt five, cut to the lines that matter.
const ERRORS: &str = "class NoTransaction(Exception):\n    pass\n";
const STORE: &str = "class Store:\n    def _ensure_transaction(self):\n        \
    if not self._transactions:\n            raise NoTransaction(\"No transaction\")\n";
const INIT: &str = "from .store import Store\nfrom .errors import NoTransaction\n";

/// The lines of its report, as pytest wrote them.
const REPORT: &str = "E           NameError: name 'NoTransaction' is not defined\n\n\
    self       = <kvtx.store.Store object at 0x?>\n\nsrc/kvtx/store.py:52: NameError\n";

fn written(store: &str, errors: &str) -> [Change; 3] {
    [
        file("src/kvtx/__init__.py", INIT),
        file("src/kvtx/errors.py", errors),
        file("src/kvtx/store.py", store),
    ]
}

#[test]
fn a_name_defined_in_another_written_file_is_named_with_its_import() {
    let change = written(STORE, ERRORS);
    let note = unimported(&change, REPORT);
    let said = "NoTransaction is defined in src/kvtx/errors.py, and src/kvtx/store.py uses it \
                without importing it: add `from kvtx.errors import NoTransaction` at the top \
                of src/kvtx/store.py.";
    assert!(note.contains(said), "{note}");
    assert_eq!(unimported(&change, &format!("{REPORT}{REPORT}")), note, "said once");
    let told = red(&change, &Applied::default(), "", REPORT, None);
    assert!(told.contains(&note), "the next attempt is told it: {told}");
    let at = REPORT.replace("src/kvtx/store.py:52", "/tmp/wt/src/kvtx/store.py:52");
    assert_eq!(unimported(&change, &at), note, "a path pytest wrote whole");
    let before = format!("src/kvtx/other.py:3: NameError\n{REPORT}");
    assert_eq!(unimported(&change, &before), note, "the file is the one named after the error");
    let init = [file("src/kvtx/__init__.py", ERRORS), file("src/kvtx/store.py", STORE)];
    assert!(unimported(&init, REPORT).contains("`from kvtx import NoTransaction`"));
    let top = [file("src/errors.py", ERRORS), file("src/kvtx/store.py", STORE)];
    assert!(unimported(&top, REPORT).contains("`from errors import NoTransaction`"));
}

#[test]
fn an_import_an_indented_name_another_file_or_no_such_error_says_nothing() {
    let imported = format!("from .errors import NoTransaction\n{STORE}");
    let indented = "def make():\n    class NoTransaction(Exception):\n        pass\n";
    let unnamed = "class NoTransact(Exception):\n    pass\n";
    for (store, errors) in [(imported.as_str(), ERRORS), (STORE, indented), (STORE, unnamed)] {
        assert_eq!(unimported(&written(store, errors), REPORT), "", "{store}{errors}");
    }
    let own = format!("{STORE}\nclass NoTransaction(Exception):\n    pass\n");
    assert_eq!(unimported(&written(&own, unnamed), REPORT), "", "the file that raised it");
    let text = [file("src/kvtx/errors.txt", ERRORS), file("src/kvtx/store.py", STORE)];
    assert_eq!(unimported(&text, REPORT), "", "a file that is no Python");
    let elsewhere = REPORT.replace("src/kvtx/store.py:52", "src/kvtx/other.py:52");
    assert_eq!(unimported(&written(STORE, ERRORS), &elsewhere), "");
    let unsaid = "E   NameError: name 'NoTransaction' is not defined\n";
    assert_eq!(unimported(&written(STORE, ERRORS), unsaid), "", "no file named");
    let other = "E   ValueError: bad\nsrc/kvtx/store.py:52: ValueError\n";
    assert_eq!(unimported(&written(STORE, ERRORS), other), "");
}

/// What 49-health-retry wrote in attempt six, cut to the lines that matter.
const SERVER: &str = "import http.server\nimport time\n\nclass H:\n    def do_GET(self):\n        \
    # json.dumps is the body\n        self.wfile.write(json.dumps({\"status\": \"ok\"}).encode())\n";
const CLIENT: &str = "import http.client\n\ndef probe(url):\n    try:\n        return 1\n    \
    except (http.client.HTTPException, socket.error):\n        return None\n";

#[test]
fn a_module_used_and_never_imported_is_named_with_its_import() {
    let change = [file("src/h/server.py", SERVER), file("src/h/client.py", CLIENT)];
    let note = unimported(&change, "");
    let json = "src/h/server.py uses json and never imports it: \
                `self.wfile.write(json.dumps({\"status\": \"ok\"}).encode())` raises NameError \
                when it runs. Add `import json` at the top of src/h/server.py.";
    assert!(note.contains(json), "{note}");
    assert!(note.contains("src/h/client.py uses socket and never imports it"), "{note}");
    assert_eq!(note.matches("never imports").count(), 2, "time is imported: {note}");
    let told = red(&change, &Applied::default(), "", "", None);
    assert!(told.contains(json), "the next attempt is told it: {told}");
    let other = [file("a.py", &format!("import jsonschema\n{SERVER}")), file("c.py", "json.x()\n")];
    assert_eq!(
        unimported(&other, "").matches("uses json").count(),
        2,
        "another module, a top line"
    );
    let parser = [file("src/csvsum.py", "p = argparse.ArgumentParser()\n")];
    assert!(unimported(&parser, "").contains("uses argparse"), "25-csv-sum");
    for import in ["import json\n", "import os, json\n", "from json import dumps\n"] {
        let named = [file("src/h/server.py", &format!("{import}{SERVER}"))];
        assert_eq!(unimported(&named, ""), "", "{import}");
    }
    let own = SERVER.replace("json.dumps({", "self.json.dumps({").replace("# json", "# x");
    let near = SERVER.replace("json.dumps({", "myjson.dumps({").replace("# json", "# x");
    let text = [file("src/h/server.txt", SERVER), file("src/h/a.py", &own), file("b.py", &near)];
    assert_eq!(unimported(&text, ""), "", "no module named by its own name");
}
