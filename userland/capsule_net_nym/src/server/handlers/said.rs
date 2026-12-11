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

//! What a clear-text frame from the gateway means for the link. Pure, so the
//! host proofs hold it to the frames a gateway sends.

/// The gateway names this when it priced a packet it had no credit for.
const OUT_OF_BANDWIDTH: &[u8] = b"out_of_bandwidth";

/// What a clear-text frame from the gateway said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Said {
    /// It priced a packet it had no credit for: ask for allowance again.
    OutOfAllowance,
    /// An error: it refused something the client sent (`error`, `typedError`).
    Refused,
    /// Anything else, an answer or a notice.
    Other,
}

/// What `text`, a frame whose `type` field reads `kind`, said.
pub fn said(text: &[u8], kind: Option<&str>) -> Said {
    if text.windows(OUT_OF_BANDWIDTH.len()).any(|w| w == OUT_OF_BANDWIDTH) {
        return Said::OutOfAllowance;
    }
    match kind {
        Some("error") | Some("typedError") => Said::Refused,
        _ => Said::Other,
    }
}
