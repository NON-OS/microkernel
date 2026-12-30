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

/// The status line once a save has landed: on a start that keeps nothing,
/// that the file lasts until power off; where keeping can be asked for, how
/// to ask. A document with formatting is told the file holds its text alone.
pub fn saved(formatting: bool, keeps: bool) -> &'static [u8] {
    match (formatting, keeps) {
        (true, _) => b"saved the text; formatting goes out with Export (.docx, .pdf, .md)",
        (false, true) => b"saved; File, Save and Keep keeps it after power off",
        (false, false) => b"saved until power off: this start keeps nothing",
    }
}
