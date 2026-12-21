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
//! The sentence the window shows for each refusal: what failed, in plain
//! words, and that nothing was enrolled.

use alloc::format;
use alloc::string::String;

use crate::refused::Refused;

const NOTHING: &str = "Nothing was enrolled.";

/// The sentence for an index that does not read as a listing of the app,
/// signed by the key it names.
pub const UNLISTED: &str =
    "The listing does not read, or is not signed by the key it names. Nothing was enrolled.";

/// A plain sentence for `r`, for the Marketplace window.
pub fn sentence(r: &Refused) -> String {
    let what = match r {
        Refused::Package => "The package is not the one the release names.",
        Refused::Trailer => "The proof trailer is not the one the release names.",
        Refused::NoReceiptNamed => "The release names no build receipt.",
        Refused::ReceiptHash => "The build receipt is not the one the release names.",
        Refused::ReceiptStep { link, field, .. } => {
            return format!(
                "The build receipt fails its {} check, at {field}. {NOTHING}",
                link.name()
            )
        }
        Refused::ReceiptOtherElf => "The build receipt is for another program.",
        Refused::ReceiptOtherTrailer => "The build receipt was admitted with another proof trailer.",
        Refused::ReceiptOtherPublisher => {
            "The build receipt was not quoted at publish for this publisher."
        }
        Refused::Capabilities => "The release asks for capabilities no app manifest names.",
        Refused::NoRootNamed => "The release names no developer root.",
        Refused::NotAppSlot => "The proof trailer is not the one an app build writes.",
        Refused::NoFold => {
            "The proof trailer does not lead to the developer root for this program and these capabilities."
        }
    };
    format!("{what} {NOTHING}")
}
