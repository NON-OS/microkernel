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

//! The kernel sources the consent pins read, each as text, and the reader
//! that drops comments so a mention in prose does not count.

pub(super) const CONSENT: &str = include_str!("../../../../src/security/workbench/consent.rs");
/// Every file of the ask module, read as one text.
pub(super) const ASK: &str = concat!(
    include_str!("../../../../src/security/workbench/ask/apply.rs"),
    include_str!("../../../../src/security/workbench/ask/asking.rs"),
    include_str!("../../../../src/security/workbench/ask/describe.rs"),
    include_str!("../../../../src/security/workbench/ask/driver_band.rs"),
    include_str!("../../../../src/security/workbench/ask/enrol.rs"),
    include_str!("../../../../src/security/workbench/ask/keys.rs"),
    include_str!("../../../../src/security/workbench/ask/lifecycle.rs"),
    include_str!("../../../../src/security/workbench/ask/mod.rs"),
    include_str!("../../../../src/security/workbench/ask/publish.rs"),
    include_str!("../../../../src/security/workbench/ask/record.rs"),
    include_str!("../../../../src/security/workbench/ask/screen.rs"),
    include_str!("../../../../src/security/workbench/ask/state.rs"),
    include_str!("../../../../src/security/workbench/ask/take.rs"),
    include_str!("../../../../src/security/workbench/ask/widening.rs"),
);
/// Every file of the MkWorkbenchConsent handler, read as one text.
pub(super) const HANDLER: &str = concat!(
    include_str!("../../../../src/syscall/microkernel/workbench_consent/enrol.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/errno.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/host.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/mod.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/ops.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/publish.rs"),
    include_str!("../../../../src/syscall/microkernel/workbench_consent/roots.rs"),
);
pub(super) const POST: &str =
    include_str!("../../../../src/kernel_core/surface_registry/input_ring/post.rs");
pub(super) const HELD: &str = include_str!("../../../../src/kernel_core/init/framebuffer/held.rs");

/// The source without its comments, so a mention in prose does not count.
pub(super) fn code(src: &str) -> String {
    src.lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}
