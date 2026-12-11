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

//! Describe the public device proof statement in the text and JSON reports.

use nonos_attest_path::Kind;

use crate::hex;
use crate::report::q;
use crate::roots::release_of;

use super::Publics;

fn root_note(root: &[u8; 32], kind: Kind) -> &'static str {
    release_of(root)
        .filter(|known| known.kind == kind)
        .map_or("development root, not a release", |known| known.name)
}

pub(super) fn json(p: &Publics) -> String {
    format!(
        "{{\"boot_root\":{},\"boot_root_note\":{},\"kernel_root\":{},\"kernel_root_note\":{},\
         \"device_root\":{},\"depth\":{},\"scope\":{},\"context\":{},\"tag\":{}}}",
        q(&hex(&p.boot_root)),
        q(root_note(&p.boot_root, Kind::Bootloader)),
        q(&hex(&p.kernel_root)),
        q(root_note(&p.kernel_root, Kind::Kernel)),
        q(&hex(&p.device_root)),
        p.depth,
        q(&hex(&p.scope)),
        q(&hex(&p.context)),
        q(&hex(&p.tag))
    )
}

pub(super) fn text(p: &Publics) -> String {
    format!(
        "  boot root {} ({})\n  kernel root {} ({})\n  device root {}\n  depth {}\n  scope {}\n  context {}\n  tag {}\n",
        hex(&p.boot_root), root_note(&p.boot_root, Kind::Bootloader),
        hex(&p.kernel_root), root_note(&p.kernel_root, Kind::Kernel),
        hex(&p.device_root), p.depth, hex(&p.scope), hex(&p.context), hex(&p.tag)
    )
}
