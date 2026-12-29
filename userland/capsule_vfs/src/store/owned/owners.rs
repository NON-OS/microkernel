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

//! Who owns each tree: a service name and the port its manifest declares.

/// A service name and the port the manifest of the owner declares for it.
/// Both must match the entry of the registry, so a name can never be met by a process
/// holding it on some other port.
pub struct Owner {
    pub name: &'static [u8],
    pub port: u32,
}

/// One owned tree. `path` is matched as whole components: the path itself,
/// or anything below it, never a name that only begins with the same bytes.
pub struct Tree {
    pub path: &'static str,
    pub owners: &'static [Owner],
}

pub(super) const WALLET: &[Owner] = &[
    Owner { name: b"app.nonos_wallet", port: 4734 },
    Owner { name: b"app.nonos_wallet.1", port: 4854 },
    Owner { name: b"app.nonos_wallet.2", port: 4856 },
];
pub(super) const SHELL: &[Owner] = &[Owner { name: b"desktop_shell", port: 4410 }];
pub(super) const SHIELD: &[Owner] = &[Owner { name: b"nonos.shield", port: 5012 }];
pub(super) const POLICY: &[Owner] = &[Owner { name: b"policy", port: 4108 }];
/// The answers of setup and its done marker: the wizard writes them, the policy
/// service reads them back at every boot, and the install app looks for
/// them to carry them to the installed disk.
pub(super) const SETUP: &[Owner] = &[
    Owner { name: b"app.setup_wizard", port: 4794 },
    Owner { name: b"policy", port: 4108 },
    Owner { name: b"app.install", port: 4932 },
];
/// The local-build consent token: only the wizard writes it at withdrawal
/// and reads it back at boot (capsule_setup_wizard/src/consent).
pub(super) const CONSENT: &[Owner] = &[Owner { name: b"app.setup_wizard", port: 4794 }];
/// The mark that asks setup to put the "Installed software" question again
/// at the next start (policy_proto setup_record/ask.rs): Settings leaves it,
/// each in every window, and the wizard reads and clears it.
pub(super) const ASK: &[Owner] = &[
    Owner { name: b"app.settings", port: 4728 },
    Owner { name: b"app.settings.1", port: 4834 },
    Owner { name: b"app.settings.2", port: 4836 },
    Owner { name: b"app.setup_wizard", port: 4794 },
];
/// The nsh records: nsh.attest seals the host keys there, writes the
/// enrolment request and reads the records of the operator back for every
/// connection. The operator moves them on and off the machine with the Files
/// app or the Terminal (docs/nsh/nsh-server-runbook.md, sections 4 and 5),
/// so those two reach the tree as well, each in every window.
pub(super) const NSH: &[Owner] = &[
    Owner { name: b"nsh.attest", port: 4486 },
    Owner { name: b"app.file_manager", port: 4724 },
    Owner { name: b"app.file_manager.1", port: 4858 },
    Owner { name: b"app.file_manager.2", port: 4860 },
    Owner { name: b"app.terminal", port: 4722 },
    Owner { name: b"app.terminal.1", port: 4740 },
    Owner { name: b"app.terminal.2", port: 4742 },
    Owner { name: b"app.terminal.3", port: 4744 },
];

/// The saved Wi-Fi networks: net.core reads them to join, Settings and the
/// setup wizard save and forget them, each in every window.
pub(super) const WIFI: &[Owner] = &[
    Owner { name: b"net.core", port: 4480 },
    Owner { name: b"app.settings", port: 4728 },
    Owner { name: b"app.settings.1", port: 4834 },
    Owner { name: b"app.settings.2", port: 4836 },
    Owner { name: b"app.setup_wizard", port: 4794 },
];

/// The market service (capsule_market Capsule.mk, service:4106:market.index).
pub(super) const MARKET: &[Owner] = &[Owner { name: b"market.index", port: 4106 }];
