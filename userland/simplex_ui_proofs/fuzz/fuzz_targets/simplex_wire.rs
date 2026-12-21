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
//! The ink of the duration beside a command block.
//! Any bytes as a line the SimpleX backend sends the chat window, read as
//! the window reads it: the JSON first, then the envelope that says which
//! reply or event it is. Nothing panics and every read ends, at any depth
//! of nesting and any length, and a line that does not parse is no message.

#![no_main]

use libfuzzer_sys::fuzz_target;
use simplex_ui_proofs::proto::envelope::incoming;
use simplex_ui_proofs::proto::json::parse;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let value = parse(&text);
    let message = incoming(&text);
    if value.is_none() {
        assert!(message.is_none(), "a line that is not JSON read as a message");
    }
});
