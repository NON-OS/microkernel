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

use super::owners::{ASK, CONSENT, MARKET, NSH, POLICY, SETUP, SHELL, SHIELD, WALLET, WIFI};
use super::Tree;

/// Every owned tree. The files of the wallet are listed one by one
/// (capsule_wallet_nonos/src/wallet/vault/path.rs and publish/files.rs),
/// because `/data/wallet.` is not a component and a prefix on it would
/// sweep in names the wallet never made.
pub const OWNED: [Tree; 17] = [
    Tree { path: "/data/wallet.vault", owners: WALLET },
    Tree { path: "/data/wallet.words", owners: WALLET },
    Tree { path: "/data/wallet.accounts", owners: WALLET },
    Tree { path: "/data/wallet.history", owners: WALLET },
    Tree { path: "/data/wallet.kind", owners: WALLET },
    Tree { path: "/data/wallet.network", owners: WALLET },
    Tree { path: "/data/wallet.attests", owners: WALLET },
    // The lock record, /nonos/lock/record (capsule_desktop_shell/src/server/lock/keep.rs).
    // Beside it the sealed list of release roots, /nonos/lock/release-roots.sealed
    // (capsule_desktop_shell/src/state/roots/place.rs).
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
    // The mark that asks setup to put one question again: only Settings
    // leaves it, so the next start asks only when the person asked there.
    // The mark itself grants nothing.
    Tree { path: "/nonos/ask", owners: ASK },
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
    // The listings published on this machine and the developer keys the
    // person trusts (capsule_market). A key written there by any other
    // capsule would be trusted at the next boot, and its listings with it.
    Tree { path: "/nonos/marketplace/local", owners: MARKET },
];
