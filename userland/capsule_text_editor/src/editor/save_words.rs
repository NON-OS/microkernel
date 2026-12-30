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

//! What the status bar says as a save starts and once it has landed, in
//! words that tell a person what to type and how long the file stays.

/// The status line as Save asks for a path: a document with no name yet is
/// told what to type, one with a name has it in the field to change.
pub fn save_prompt(untitled: bool) -> &'static [u8] {
    if untitled {
        b"save as: type a name such as notes.txt, then Enter; Esc cancels"
    } else {
        b"save path, Enter to write, Esc cancels"
    }
}
