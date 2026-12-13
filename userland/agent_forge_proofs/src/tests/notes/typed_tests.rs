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
//! A type of typing a written file indexes in a hint and never imports is
//! named with its import; one imported, one read through `typing.` and a
//! name only like it say nothing.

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
