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

//! What each part of the screen is, and the escape that colours it on the
//! terminal at hand.
//!
//! The colours are the NØNOS brand tokens: ink #0A0B0D ground, paper
//! #F2F3F7 text, NØNOS Cyan #66FFFF for the brand and for what is known
//! good. Syntax roles the palette has no token for take the nearest common
//! terminal colour, chosen to read on ink: red for what will fail, amber
//! for quoted text, a lightened technical blue for variables. Colour is
//! never the only signal: what matters is also bold, underlined or worded.
//! On a terminal without colour only bold, underline and reverse are used.

/// How many colours the terminal shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Mono,
    Ansi16,
    Ansi256,
    Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    /// A command that exists.
    Command,
    /// A command word that names nothing.
    Unknown,
    Keyword,
    /// A flag: a word starting with `-`.
    Flag,
    Quoted,
    Var,
    /// `;`, `&&`, `||`, `|`, `&`.
    Operator,
    Redirect,
    /// A path that exists.
    Path,
    /// The suggestion drawn after the cursor.
    Hint,
    /// An unsafe character, drawn escaped.
    Escaped,
    /// The prompt's user and host.
    Identity,
    /// The prompt's directory.
    Cwd,
    /// The brand mark and what is verified.
    Brand,
    /// A failure the prompt reports.
    Bad,
    /// The selected entry of the completion menu.
    Selected,
    /// The line under the menu or search saying where one stands.
    Status,
    /// Where a search matched.
    Match,
}

const RESET: &[u8] = b"\x1b[0m";

/// The escape that starts `style` on a terminal showing `colour`, after a
/// reset. Plain is the reset alone.
pub fn sgr(style: Style, colour: Colour) -> &'static [u8] {
    use Colour::*;
    use Style::*;
    match (style, colour) {
        (Plain, _) => RESET,
        (Escaped | Selected, _) => b"\x1b[0;7m",
        (Path, _) => b"\x1b[0;4m",
        (Command, Mono)
        | (Keyword, Mono)
        | (Identity, Mono)
        | (Brand, Mono)
        | (Bad, Mono)
        | (Match, Mono) => b"\x1b[0;1m",
        (Unknown, Mono) => b"\x1b[0;4m",
        (_, Mono) => RESET,

        (Command, Ansi16) => b"\x1b[0;96m",
        (Command, Ansi256) => b"\x1b[0;38;5;87m",
        (Command, Rgb) => b"\x1b[0;38;2;102;255;255m",
        (Keyword, Ansi16) => b"\x1b[0;1;96m",
        (Keyword, Ansi256) => b"\x1b[0;1;38;5;87m",
        (Keyword, Rgb) => b"\x1b[0;1;38;2;102;255;255m",
        (Unknown, Ansi16) => b"\x1b[0;91m",
        (Unknown, Ansi256) => b"\x1b[0;38;5;203m",
        (Unknown, Rgb) => b"\x1b[0;38;2;255;92;92m",
        (Flag, _) => RESET,
        (Quoted, Ansi16) => b"\x1b[0;33m",
        (Quoted, Ansi256) => b"\x1b[0;38;5;222m",
        (Quoted, Rgb) => b"\x1b[0;38;2;255;215;135m",
        (Var, Ansi16) => b"\x1b[0;94m",
        (Var, Ansi256) => b"\x1b[0;38;5;69m",
        (Var, Rgb) => b"\x1b[0;38;2;107;123;255m",
        (Operator | Redirect, _) => b"\x1b[0;1m",
        (Hint | Status, Ansi16) => b"\x1b[0;90m",
        (Hint | Status, Ansi256) => b"\x1b[0;38;5;245m",
        (Hint | Status, Rgb) => b"\x1b[0;38;2;138;142;153m",
        (Identity, Ansi16) => b"\x1b[0;1;97m",
        (Identity, Ansi256) => b"\x1b[0;1;38;5;255m",
        (Identity, Rgb) => b"\x1b[0;1;38;2;242;243;247m",
        (Cwd | Brand, Ansi16) => b"\x1b[0;96m",
        (Cwd | Brand, Ansi256) => b"\x1b[0;38;5;87m",
        (Cwd | Brand, Rgb) => b"\x1b[0;38;2;102;255;255m",
        (Bad, Ansi16) => b"\x1b[0;1;91m",
        (Bad, Ansi256) => b"\x1b[0;1;38;5;203m",
        (Bad, Rgb) => b"\x1b[0;1;38;2;255;92;92m",
        (Match, _) => b"\x1b[0;1;4m",
    }
}

pub fn reset() -> &'static [u8] {
    RESET
}
