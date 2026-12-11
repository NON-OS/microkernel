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

//! Trees of the store that belong to one capsule, as a rule on stored paths.
//!
//! The wallet sealed account and recovery words, the lock screen
//! verifier, the git credentials the shell keeps and the shield live store
//! were served to any FileSystem holder. Sealing keeps them secret from a
//! capsule that reads them, but not whole against one that writes: a capsule
//! could plant a record of its choosing where the owner would load it (H-22).
//! The request gate (server/fs_gate/owned.rs) lets only the capsule that owns
//! a tree reach a path in it, and tells every other caller the path does not
//! exist; the store leaves the owned trees out of every walk that starts
//! outside them (fdtable/shown.rs), as it leaves out the guarded trees.

use super::guarded::guarded;

/// A service name and the port the manifest of the owner declares for it. Both
/// must match the entry of the registry, so a name can never be met by a process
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

const WALLET: &[Owner] = &[
    Owner { name: b"app.nonos_wallet", port: 4734 },
    Owner { name: b"app.nonos_wallet.1", port: 4854 },
    Owner { name: b"app.nonos_wallet.2", port: 4856 },
];
const SHELL: &[Owner] = &[Owner { name: b"desktop_shell", port: 4410 }];
const SHIELD: &[Owner] = &[Owner { name: b"nonos.shield", port: 5012 }];
const POLICY: &[Owner] = &[Owner { name: b"policy", port: 4108 }];
/// Setup answers and its done marker: the wizard writes them, the policy
/// service reads them back at every boot, and the install app looks for
/// them to carry them to the installed disk.
const SETUP: &[Owner] = &[
    Owner { name: b"app.setup_wizard", port: 4794 },
    Owner { name: b"policy", port: 4108 },
    Owner { name: b"app.install", port: 4932 },
];
/// The local-build consent token: only the wizard writes it at withdrawal
/// and reads it back at boot (capsule_setup_wizard/src/consent).
const CONSENT: &[Owner] = &[Owner { name: b"app.setup_wizard", port: 4794 }];
/// The nsh records: nsh.attest seals the host keys there, writes the
/// enrolment request and reads the operator records back for every
/// connection. The operator moves them on and off the machine with the Files
/// app or the Terminal (docs/nsh/nsh-server-runbook.md, sections 4 and 5),
/// so those two reach the tree as well, each in every window.
const NSH: &[Owner] = &[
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
const WIFI: &[Owner] = &[
    Owner { name: b"net.core", port: 4480 },
    Owner { name: b"app.settings", port: 4728 },
    Owner { name: b"app.settings.1", port: 4834 },
    Owner { name: b"app.settings.2", port: 4836 },
    Owner { name: b"app.setup_wizard", port: 4794 },
];

/// Every owned tree. The files of the wallet are listed one by one
/// (capsule_wallet_nonos/src/wallet/vault/path.rs and publish/files.rs),
/// because `/data/wallet.` is not a component and a prefix on it would
/// sweep in names the wallet never made.
pub const OWNED: [Tree; 14] = [
    Tree { path: "/data/wallet.vault", owners: WALLET },
    Tree { path: "/data/wallet.words", owners: WALLET },
    Tree { path: "/data/wallet.accounts", owners: WALLET },
    Tree { path: "/data/wallet.kind", owners: WALLET },
    Tree { path: "/data/wallet.network", owners: WALLET },
    Tree { path: "/data/wallet.attests", owners: WALLET },
    // The lock record, /nonos/lock/record (capsule_desktop_shell/src/server/lock/keep.rs).
    Tree { path: "/nonos/lock", owners: SHELL },
    // Where the shell keeps the git credentials' sealed records.
    Tree { path: "/data/shell/git-cred", owners: SHELL },
    // The live store of the shield, /run/shield/<address> (capsule_shield/src/ops/folder.rs).
    // In RAM and empty each boot, so making the directory is the owner too,
    // or another capsule could make it first and fill it.
    Tree { path: "/run/shield", owners: SHIELD },
    // What Settings changed, kept across boots (policy_proto settings_record.rs):
    // the network route, auto-lock, lock on lid and the apps turned off among
    // them. Written by any other capsule, the next boot would restore its
    // choice: the clearnet in place of the chosen route, a screen that never
    // locks.
    Tree { path: "/nonos/settings", owners: POLICY },
    // Setup answers and done marker (policy_proto setup_record/layout.rs),
    // restored at boot under the settings above.
    Tree { path: "/nonos/setup", owners: SETUP },
    // The local-build consent token. Any FileSystem holder that read it
    // before a withdrawal could write it back after, and the next boot
    // would restore the consent the person withdrew (NKA-2026-128).
    Tree { path: "/nonos/consent", owners: CONSENT },
    // The nsh records (capsule_nsh_attest/src/store.rs). roles.anchor is the
    // one key the role table is checked against, so whoever writes it and a
    // table signed under their own key decides who logs in and with what
    // role.
    Tree { path: "/nonos/nsh", owners: NSH },
    // The saved Wi-Fi networks and their passphrases (nonos_wifi_client
    // saved/file.rs). They are sealed under the machine key
    // "wifi/saved-networks" label, which the kernel gives any Crypto holder,
    // so the file itself is what keeps them from every other capsule.
    Tree { path: "/nonos/wifi", owners: WIFI },
];

/// The tree the normalized `path` is in, if any.
pub fn tree_of(path: &str) -> Option<&'static Tree> {
    OWNED.iter().find(|t| match path.strip_prefix(t.path) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    })
}

/// Whether the normalized `path` holds an owned tree below it, as `/`,
/// `/data` and `/run` do: what a copy, removal or rename of it would carry.
pub fn holds_owned(path: &str) -> bool {
    OWNED.iter().any(|t| match t.path.strip_prefix(path) {
        Some(rest) => path.ends_with('/') || rest.starts_with('/'),
        None => false,
    })
}

/// Whether the normalized `path` is in a tree a walk leaves out unless it
/// starts inside that tree: a guarded tree (guarded.rs) or an owned one.
pub fn hidden(path: &str) -> bool {
    guarded(path) || tree_of(path).is_some()
}
