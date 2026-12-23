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

//! Who may hold the two capabilities that reach past the work of a capsule,
//! stated as what is true on every image rather than as a wish (U3).
//!
//! Admin: the kernel asks for it on a capability grant or revoke alone.
//! Reboot, shutdown, the policy push and the ACPI calls take bits of their
//! own (PowerControl, PolicyPush, AcpiOwner), so no capsule signed
//! manifest names Admin. The claim names init alone, and any other holder,
//! the policy, ACPI and power capsules among them, is a red.
//!
//! Debug writes to the serial console. A standard image lets capsules use
//! it (`capsule-serial-debug`) and the Linux personality holds it on every
//! image, so "nothing can write a log" is false there. What must hold is
//! narrower: nothing that takes keys or input, or holds a secret, can log;
//! the kernel withholds Debug from such a capsule off the dev profile
//! (`secret_log`), and this check reads whether it did.

pub const DEBUG: u64 = 1 << 8;
pub const ADMIN: u64 = 1 << 9;
pub const INPUT_SOURCE: u64 = 1 << 21;
pub const KEYRING: u64 = 1 << 28;
pub const DEVICE_SECRET: u64 = 1 << 35;
pub const INPUT_CONSUMER: u64 = 1 << 36;
pub const ENROL: u64 = 1 << 51;
/// What a logging capsule must not also see.
pub const SECRETS: u64 = INPUT_SOURCE | KEYRING | DEVICE_SECRET | INPUT_CONSUMER | ENROL;

/// The process names the kernel gives the Admin holders.
pub const ADMIN_HOLDERS: &[&[u8]] = &[b"init"];

/// A rule, and what it means when it is broken.
pub type Rule = (&'static str, &'static str);

pub const ADMIN_CLAIM: Rule =
    ("Admin belongs to init alone", "A program other than init holds Admin.");
pub const LOG_CLAIM: Rule = (
    "No program that sees keys or secrets can log",
    "A program that sees keys, input or secrets can also write to the log.",
);
pub const RECORD_CLAIM: Rule = (
    "Every admitted program shows what it holds",
    "A program the kernel admitted with capabilities shows none.",
);
pub const OWN_CLAIM: Rule = (
    "This window holds exactly what it declares",
    "This window holds other capabilities than its manifest declares.",
);

/// Holders of `mask` whose name is not in `named`.
pub fn beyond<'a>(caps: impl Iterator<Item = (u64, &'a [u8])>, mask: u64, named: &[&[u8]]) -> u32 {
    caps.filter(|(m, n)| m & mask != 0 && !named.contains(n)).count() as u32
}

/// Capsules that can log and also see keys, input or a secret.
pub fn secret_loggers(caps: impl Iterator<Item = u64>) -> u32 {
    caps.filter(|m| m & DEBUG != 0 && m & SECRETS != 0).count() as u32
}

/// Admitted programs whose row shows no capability at all. A Linux guest
/// holds none and has no entry, so it is not one of them.
pub fn blank(rows: impl Iterator<Item = (u32, u64)>, admitted: &[(u32, u64)]) -> u32 {
    let with_some = |pid| admitted.iter().any(|&(of, caps)| of == pid && caps != 0);
    rows.filter(|&(pid, caps)| caps == 0 && with_some(pid)).count() as u32
}
