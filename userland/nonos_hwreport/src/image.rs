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

//! The image line: the BLAKE3 digest of the booted image, as the kernel
//! measures it. It is the same on every machine that boots that image, so it
//! names a release and no machine.
//!
//! ```text
//! image <64 lower-case hex digits>
//! ```

use crate::parse_fields::hex;
use crate::sink::Sink;

/// The line written to `out`; true if it did not fit.
pub fn line(digest: &[u8; 32], out: &mut Sink) -> bool {
    out.bytes(b"image ");
    for b in digest {
        out.hex(u64::from(*b), 2);
    }
    out.bytes(b"\n").full()
}

/// An `image` line after its kind: the digest and nothing else.
pub(crate) fn ok(w: &[u8]) -> bool {
    hex(w, 64)
}
