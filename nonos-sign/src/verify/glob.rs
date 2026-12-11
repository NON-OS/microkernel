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

// The rule of the kernel (src/security/nonos_id_cert/schema/glob_match.rs),
// copied exactly; this crate builds from its own directory and cannot
// include it. Only a glob ending in `.*` is a wildcard: it matches its
// prefix and any name below it. Every other glob is a literal name. The
// tool used to take any trailing `*` as a prefix wildcard and not match
// the bare prefix, so it signed manifests the kernel refused
// (NKA-2026-160). userland/kernel_proofs glob_parity compares the two.
pub fn glob_match(glob: &str, candidate: &str) -> bool {
    if let Some(prefix) = glob.strip_suffix(".*") {
        candidate == prefix
            || (candidate.starts_with(prefix)
                && candidate.as_bytes().get(prefix.len()) == Some(&b'.'))
    } else {
        glob == candidate
    }
}
