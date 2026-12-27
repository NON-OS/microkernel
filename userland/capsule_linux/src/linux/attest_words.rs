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
//! Why a program was not proved, one sentence for each way the proof can be
//! refused before the program runs, each naming what was missing or who
//! refused. No crate paths here, so host proofs mount this file as it is.
//! The Terminal shows it after "its proof was refused" (start_guest.rs).

/// No proof trailer beside the program: nothing to prove it with.
pub const NO_TRAILER: &str = "no proof trailer (.zk_trailer.bin) beside it";
/// A publisher certificate beside it, and no manifest to go with it.
pub const NO_MANIFEST: &str =
    "its publisher certificate is beside it, but its manifest (.manifest.bin) is not";
/// No certificate beside it, so it was taken as software this machine
/// installed, which setup did not allow or which changed after.
pub const NO_CERT: &str = "no publisher certificate (.nonos_id_cert.bin) beside it, and this      machine runs software installed here only when setup allows it (\"Also software installed      here\") and only as it was installed";
/// The program begins with a signing domain, as a policy does.
pub const A_DOMAIN: &str = "it begins with a signing domain, as a policy does, never a program";

/// The kernel's answer to a publisher proof, by its errno.
pub fn kernel_refused(errno: i64) -> &'static str {
    match errno {
        -13 => "the kernel refused it: its certificate, manifest and proof do not vouch for these bytes",
        -22 => "its certificate, manifest or proof is malformed",
        -12 => "the kernel had no memory free to check its proof",
        -27 => "it is too large for the kernel to check",
        -14 => "the kernel could not read what it was given",
        _ => "the kernel could not check its proof",
    }
}
