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

//! The target a manifest checked by MkCapsuleVerify must name. A capsule is
//! held to the target the kernel was built for, as a spawn holds it. The
//! Linux personality, the one caller that hosts guests (ForeignExec), proves
//! Linux programs with this call before it runs them, and each is signed for
//! the Linux target of the kernel's own architecture
//! (userland/linux_userland/Userland.mk, CAPSULE_TARGET): held to the
//! kernel's target, every Linux program was refused, perl as python3. Such a
//! caller is held to that Linux target instead when its manifest names it,
//! and to the kernel's otherwise; no other caller is. Pure, so kernel_proofs
//! holds it.

/// The Linux target of the architecture of `kernel`, a `<arch>-nonos-user`
/// target; None for any other.
pub fn linux_of(kernel: &str) -> Option<&str> {
    let arch = kernel.strip_suffix("-nonos-user")?;
    match arch {
        "x86_64" => Some("x86_64-unknown-linux-musl"),
        "aarch64" => Some("aarch64-unknown-linux-musl"),
        "riscv64" => Some("riscv64gc-unknown-linux-musl"),
        _ => None,
    }
}

/// The target the manifest that names `named` is checked against: the
/// Linux target of the kernel's architecture when a caller that hosts
/// guests (`hosts_guests`) asks and the manifest names exactly that, else
/// the kernel's own target.
pub fn admitted<'a>(named: &str, kernel: &'a str, hosts_guests: bool) -> &'a str {
    match linux_of(kernel) {
        Some(linux) if hosts_guests && named == linux => linux,
        _ => kernel,
    }
}
