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

//! The flags each command takes, for Tab to offer after a `-`.

/// A flag and what it does.
pub type Flag = (&'static [u8], &'static [u8]);

/// The flags each command takes, with what each does, for Tab to offer
/// after a `-`. The proofs run every one of them.
pub const FLAGS: &[(&[u8], &[Flag])] = &[
    (
        b"grep",
        &[
            (b"-i", b"ignore case"),
            (b"-v", b"keep the lines without the text"),
            (b"-n", b"number the lines kept"),
            (b"-c", b"only how many lines"),
        ],
    ),
    (b"sort", &[(b"-n", b"by the leading number"), (b"-r", b"backwards"), (b"-u", b"one of each")]),
    (b"uniq", &[(b"-c", b"count each line")]),
    (b"cut", &[(b"-d", b"the character fields are split at"), (b"-f", b"the field to keep")]),
    (b"wc", &[(b"-l", b"lines only"), (b"-w", b"words only"), (b"-c", b"bytes only")]),
    (b"head", &[(b"-n", b"how many lines")]),
    (b"tail", &[(b"-n", b"how many lines")]),
    (b"hash", &[(b"-a", b"the algorithm: sha256 or sha512")]),
    (b"hex", &[(b"-d", b"decode hex back to text")]),
    (b"b64", &[(b"-d", b"decode base64 back to text")]),
    (
        b"test",
        &[
            (b"-eq", b"numbers equal"),
            (b"-ne", b"numbers differ"),
            (b"-lt", b"less than"),
            (b"-le", b"at most"),
            (b"-gt", b"greater than"),
            (b"-ge", b"at least"),
            (b"-n", b"the text is not empty"),
            (b"-z", b"the text is empty"),
        ],
    ),
];

/// The flags `name` takes.
pub fn flags(name: &[u8]) -> &'static [Flag] {
    FLAGS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, f)| f)
}
