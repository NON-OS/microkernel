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

//! Why a trailer was refused, by stage and stable code.

/// Why a trailer was refused. Each has a stable stage name and code, for a
/// log or a script; the codes follow the STARK band of the boot gate for the
/// the refusals of verifier (400 plus `Refusal::code`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a v4 trailer of the expected kind: magic, kind byte, a length out
    /// of bound, an inner path that is not a v3 path, or bytes past the proof.
    Malformed,
    /// A development trailer (the path alone), and development trailers were
    /// not allowed.
    PathOnlyRefused,
    /// The path does not fold to the root for this context.
    Path,
    /// The root is not four canonical field words, so no proof can bind it.
    Root,
    /// The kind has no public words in the attestation statement.
    Publics,
    /// The STARK verifier of Format 7 refused the proof, or its header named no
    /// format the slot takes.
    Stark(nox_verify::Refusal, &'static str),
    /// The STARK verifier of Format 8 refused the proof.
    Stark8(nox_verify::format8::Refusal),
}

impl Refused {
    pub fn stage(self) -> &'static str {
        match self {
            Refused::Malformed => "parse",
            Refused::PathOnlyRefused => "development",
            Refused::Path => "path",
            Refused::Root => "root",
            Refused::Publics => "publics",
            Refused::Stark(..) | Refused::Stark8(_) => "stark",
        }
    }

    pub fn code(self) -> u32 {
        match self {
            Refused::Malformed => 300,
            Refused::PathOnlyRefused => 301,
            Refused::Path => 302,
            Refused::Root => 303,
            Refused::Publics => 304,
            Refused::Stark(r, _) => 400 + r.code(),
            Refused::Stark8(r) => 480 + eight(r),
        }
    }

    pub fn reason(self) -> String {
        match self {
            Refused::Malformed => "not a v4 trailer of this kind".into(),
            Refused::PathOnlyRefused => {
                "a development trailer (path only, no STARK); a release refuses it".into()
            }
            Refused::Path => "the path does not fold to the root for this measurement".into(),
            Refused::Root => "the root is not four canonical field words".into(),
            Refused::Publics => "the statement has no public words for this kind".into(),
            Refused::Stark(r, why) if why != r.reason() => {
                format!("the STARK was refused: {} ({why})", r.reason())
            }
            Refused::Stark(r, _) => format!("the STARK was refused: {}", r.reason()),
            Refused::Stark8(r) => format!("the format 8 STARK was refused: {r:?}"),
        }
    }
}

/// The refusal of Format 8 as an offset in its own band, 480 to 482: the words,
/// the encoding, then the engine.
const fn eight(r: nox_verify::format8::Refusal) -> u32 {
    match r {
        nox_verify::format8::Refusal::Words => 0,
        nox_verify::format8::Refusal::Encoding => 1,
        nox_verify::format8::Refusal::Proof(_) => 2,
    }
}
