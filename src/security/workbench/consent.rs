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

//! A person approval of one widening of a workbench.
//!
//! Creating a workbench and granting it more are widenings: each needs a
//! the act of person that no capsule can forge or read. That act is a code the
//! kernel shows on its consent strip, typed back on the keyboard while the
//! kernel holds it (ask/). The one place a `Consent` is made is where an
//! ask that was answered so is applied, and each is spent on the one
//! registry call that ask named. Narrowing (revoke, pause, resume) needs
//! none.
//!
//! What this trusts, stated so it can be checked: the kernel, the
//! framebuffer it writes last, and the keyboard drivers, which already see
//! every key the person presses. It does not trust the compositor, the
//! desktop shell, or any application, the members of a workbench included.

/// Proof that a person approved this one widening. Neither cloned nor
/// copied, so one approval is spent once.
pub struct Consent {
    _sealed: (),
}

impl Consent {
    /// Made only by ask/apply.rs, for an ask whose code was typed back.
    pub(super) fn typed_back() -> Self {
        Consent { _sealed: () }
    }
}
