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

//! Which root table the boot reads the firmware's tables from (ACPI 6.5,
//! 5.2.5.3; recalled, unverified): the XSDT when the RSDP names one and it
//! reads; else, the registry made fresh, the RSDT when the RSDP names one;
//! with neither read, no table is, and the last refusal is the answer. Each
//! step is the caller's, on the registry it hands in, so the host proofs
//! drive it with tables that read or do not. Pure.

use super::other::missing::{NO_ROOT, XSDT_NOT_READ};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Root {
    Xsdt,
    Rsdt,
}

/// `names`: whether the RSDP names the XSDT and the RSDT; `last`, the
/// answer when it names neither; `say`, each line and the refusal before it.
pub(crate) fn pick<C, E>(
    reg: &mut C,
    names: [bool; 2],
    mut last: E,
    read: &mut dyn FnMut(&mut C, Root) -> Result<(), E>,
    fresh: &mut dyn FnMut(&mut C),
    say: &mut dyn FnMut(&'static str, &E),
) -> Result<Root, E> {
    for (root, named) in [Root::Xsdt, Root::Rsdt].into_iter().zip(names) {
        if !named {
            continue;
        }
        match read(reg, root) {
            Ok(()) => return Ok(root),
            Err(e) => last = e,
        }
        if root == Root::Xsdt {
            say(XSDT_NOT_READ, &last);
            fresh(reg);
        }
    }
    say(NO_ROOT, &last);
    Err(last)
}
