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

//! What the command line asks for. `hwreport` writes the report to a file
//! in the home directory and shows its path and bytes; `hwreport --print`
//! writes the report to its output alone; `hwreport --with-receipt` writes
//! the receipt to the file instead, with a warning that a receipt identifies
//! the machine; `hwreport --seal` writes the receipt, the report and the
//! quote of the TPM over it, to its output; `hwreport --send` seals it and,
//! once the person types the code the console shows, hands it to
//! nonos.prove.fetch to carry over Nym or Tor. Anything else is refused by
//! name.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The report, to a file in the home directory.
    Save,
    /// The receipt, to a file in the home directory.
    SaveReceipt,
    /// The report, to the output alone.
    Print,
    Seal,
    Send,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A word that is none of the flags.
    Unknown,
    /// More than one word after the program name.
    TooMany,
}

impl Refused {
    /// What the person is told.
    pub fn words(self) -> &'static str {
        match self {
            Refused::Unknown => {
                "unknown argument; it takes none, --print, --with-receipt, --seal or --send"
            }
            Refused::TooMany => {
                "too many arguments; it takes none, --print, --with-receipt, --seal or --send"
            }
        }
    }
}

pub const PRINT: &[u8] = b"--print";
pub const SEAL: &[u8] = b"--seal";
pub const SEND: &[u8] = b"--send";
pub const WITH_RECEIPT: &[u8] = b"--with-receipt";

/// The argv as the kernel hands it over: NUL-separated, the program name
/// first. Empty words, as a trailing NUL leaves, are not arguments.
pub fn ask(argv: &[u8]) -> Result<Ask, Refused> {
    let mut words = argv.split(|b| *b == 0).filter(|w| !w.is_empty()).skip(1);
    let first = words.next();
    if words.next().is_some() {
        return Err(Refused::TooMany);
    }
    match first {
        None => Ok(Ask::Save),
        Some(w) if w == PRINT => Ok(Ask::Print),
        Some(w) if w == WITH_RECEIPT => Ok(Ask::SaveReceipt),
        Some(w) if w == SEAL => Ok(Ask::Seal),
        Some(w) if w == SEND => Ok(Ask::Send),
        Some(_) => Err(Refused::Unknown),
    }
}
