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

//! What the command line asks for. `hwreport` writes the report to its
//! output; `hwreport --seal` writes the receipt, the report and the TPM
//! quote over it; `hwreport --send` seals it and, once the person types the
//! code the console shows, hands it to nonos.prove.fetch to carry over Nym
//! or Tor. Anything else is refused by name.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Report,
    Seal,
    Send,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A word that is not `--seal` or `--send`.
    Unknown,
    /// More than one word after the name of the program.
    TooMany,
}

pub const SEAL: &[u8] = b"--seal";
pub const SEND: &[u8] = b"--send";

/// The argv as the kernel hands it over: NUL-separated, the program name
/// first. Empty words, as a trailing NUL leaves, are not arguments.
pub fn ask(argv: &[u8]) -> Result<Ask, Refused> {
    let mut words = argv.split(|b| *b == 0).filter(|w| !w.is_empty()).skip(1);
    let first = words.next();
    if words.next().is_some() {
        return Err(Refused::TooMany);
    }
    match first {
        None => Ok(Ask::Report),
        Some(w) if w == SEAL => Ok(Ask::Seal),
        Some(w) if w == SEND => Ok(Ask::Send),
        Some(_) => Err(Refused::Unknown),
    }
}
