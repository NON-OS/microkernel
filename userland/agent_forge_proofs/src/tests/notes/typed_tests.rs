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
//! A type of typing a written file indexes in a hint, or a name it calls
//! bare that lives in a module, and never imports is named with its
//! import; one imported, one read through its module, one the file defines
//! and a name only like it say nothing.

use agent_forge::forge::unimported;
use agent_forge::tree::Change;

fn note(text: &str) -> String {
    let change =
        Change { path: "src/board/server.py".into(), before: None, after: Some(text.into()) };
    unimported(&[change], "")
}

/// What 45-message-board wrote in attempt five, cut to the lines that matter.
const SERVER: &str = "from typing import Callable\n\n\
    def start_server(port=0) -> Tuple[int, Callable[[], None]]:\n    return 0, stop\n";

#[test]
fn a_type_indexed_and_never_imported_is_named_with_its_import() {
    let said = "src/board/server.py uses Tuple and never imports it: `def start_server(port=0) \
                -> Tuple[int, Callable[[], None]]:` raises NameError when it runs. Add `from \
                typing import Tuple` at the top of src/board/server.py.";
    assert!(note(SERVER).contains(said), "{}", note(SERVER));
    assert_eq!(note(SERVER).matches("never imports").count(), 1, "Callable is imported");
    for t in ["Dict", "List", "Optional", "Union"] {
        let text = format!("def f(x: {t}[int]):\n    pass\n");
        assert!(note(&text).contains(&format!("`from typing import {t}`")), "{t}");
    }
    let callable = "def f(x: Callable[[], None]):\n    pass\n";
    assert!(note(callable).contains("`from typing import Callable`"));
}

#[test]
fn an_imported_type_a_typing_read_or_a_like_name_says_nothing() {
    let imported = format!("from typing import Tuple\n{SERVER}");
    let read = SERVER.replace("-> Tuple[", "-> typing.Tuple[");
    let like = SERVER.replace("-> Tuple[", "-> MyTuple[");
    let module = SERVER.replace("-> Tuple[", "-> Tuple.x[");
    for text in [imported.as_str(), &read, &like, &module] {
        assert_eq!(note(text), "", "{text}");
    }
}

const STORE: &str = "def start():\n    httpd.store = SimpleNamespace(todos={})\n";

#[test]
fn a_module_name_called_bare_and_never_imported_is_named_with_its_import() {
    let said = "src/board/server.py uses SimpleNamespace and never imports it: `httpd.store = \
                SimpleNamespace(todos={})` raises NameError when it runs. Add `from types \
                import SimpleNamespace` at the top of src/board/server.py.";
    assert!(note(STORE).contains(said), "{}", note(STORE));
    let parse = "def f(p):\n    return parse_qs(urlsplit(p).query)\n";
    assert!(note(parse).contains("`from urllib.parse import parse_qs`"), "{}", note(parse));
    assert!(note(parse).contains("`from urllib.parse import urlsplit`"), "{}", note(parse));
}

#[test]
fn a_module_name_imported_read_through_its_module_or_defined_says_nothing() {
    for text in [
        format!("from types import SimpleNamespace\n{STORE}"),
        STORE.replace("= SimpleNamespace(", "= types.SimpleNamespace("),
        format!("class SimpleNamespace:\n    pass\n{STORE}"),
        format!("def SimpleNamespace(**kw):\n    return kw\n{STORE}"),
        format!("SimpleNamespace = dict\n{STORE}"),
        STORE.replace("    httpd", "    SimpleNamespace = dict\n    httpd"),
        STORE.replace("= SimpleNamespace(", "= MySimpleNamespace("),
        "s = ThreadingHTTPServer(('', 0), H)\n"
            .replace("s =", "from http.server import ThreadingHTTPServer\ns ="),
    ] {
        assert_eq!(note(&text), "", "{text}");
    }
}
