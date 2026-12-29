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

//! Trees of the store owned by one capsule (capsule_vfs/src/store/owned.rs,
//! server/fs_gate/owned.rs, reach.rs `owned_reaches`): the files of the wallet,
//! the lock record, the shell git credentials and the shield live store
//! are reached only by their owner, by the service name and port its
//! manifest declares; a stranger is told they do not exist, and no walk that
//! starts outside a tree counts, sorts, caps or shows it. The shipping rules
//! and store, included by path, with the registry played by `REGISTRY`.

use std::cell::RefCell;

use super::dirstat::dirstat;
use super::guard_tests::pair;
use super::owned;
use super::reach::{caller_of, owned_reaches, reaches};
use super::search::search;
use crate::files_fixture::{put, SEARCH_CONTENT};
use crate::protocol::{
    Request, HDR_LEN, OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_JOURNAL_TOUCH, OP_LIST, OP_MKDIR, OP_OPEN,
    OP_READ, OP_RENAME, OP_RMDIR, OP_SEARCH, OP_STAT, OP_STORE_INSTALL, OP_STORE_PERSIST,
    OP_STORE_REMOVE, OP_STORE_UNINSTALL, OP_TRUNCATE, OP_UNLINK,
};
use crate::store::Store;

const WALLET: u32 = 70;
const WALLET_1: u32 = 71;
const SHELL: u32 = 80;
const SHIELD: u32 = 90;
const STRANGER: u32 = 99;
const GUEST: u32 = 120;
const POLICY: u32 = 130;
const SETUP: u32 = 131;
const INSTALL: u32 = 132;
const NSH_ATTEST: u32 = 140;
const TERMINAL: u32 = 141;
const FILES_2: u32 = 142;
const NET_CORE: u32 = 150;
const SETTINGS_1: u32 = 151;

std::thread_local! {
    /// The registry the proofs play: (name, pid, port).
    static REGISTRY: RefCell<Vec<(&'static [u8], u32, u32)>> = const { RefCell::new(Vec::new()) };
}

/// The answer of the registry for `name`, as live.rs `owner` gives it.
fn service_owner(name: &[u8]) -> Option<(u32, u32)> {
    REGISTRY
        .with(|r| r.borrow().iter().find(|(n, _, _)| *n == name).map(|&(_, pid, port)| (pid, port)))
}

/// The registry as a booted system holds it: each owner on its manifest port.
fn boot() {
    REGISTRY.with(|r| {
        *r.borrow_mut() = vec![
            (b"app.nonos_wallet" as &[u8], WALLET, 4734),
            (b"app.nonos_wallet.1", WALLET_1, 4854),
            (b"desktop_shell", SHELL, 4410),
            (b"nonos.shield", SHIELD, 5012),
            // A tool that holds FileSystem, as some fifty capsules do.
            (b"tool.sd", STRANGER, 4822),
            (b"nsh.attest", NSH_ATTEST, 4486),
            (b"app.terminal", TERMINAL, 4722),
            (b"app.file_manager.2", FILES_2, 4860),
            (b"net.core", NET_CORE, 4480),
            (b"app.settings.1", SETTINGS_1, 4834),
            (b"policy", POLICY, 4108),
            (b"app.setup_wizard", SETUP, 4794),
            (b"app.install", INSTALL, 4932),
        ]
    });
}

/// Whether vfs serves `op` with `payload` (caller pid first) from `sender`
/// through both path gates, composed as refuse.rs composes them: the Linux
/// guard, here with no ForeignExec but those of the kernel, then the owned trees.
/// `the_gate_is_composed_as_these_proofs_play_it` holds refuse.rs to this.
fn served(op: u16, payload: &[u8], sender: u32) -> bool {
    let (named, rest) = match payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender, &[][..]),
    };
    let caller = caller_of(sender, named);
    let linux = reaches(op, rest, crate::normalize, || caller == 0);
    let owned = caller == 0
        || owned_reaches(op, rest, crate::normalize, |tree| {
            owned::owns(tree, caller, service_owner)
        });
    linux && owned
}

/// `served` for a caller sending for itself.
fn gate(op: u16, rest: &[u8], caller: u32) -> bool {
    let mut payload = caller.to_le_bytes().to_vec();
    payload.extend_from_slice(rest);
    served(op, &payload, caller)
}

fn two(a: &str, b: &str) -> Vec<u8> {
    let mut out = pair(a);
    out.extend(pair(b));
    out
}

const OWNED_PATHS: [(&str, u32); 18] = [
    ("/data/wallet.vault", WALLET),
    ("/data/wallet.words", WALLET),
    ("/data/wallet.accounts", WALLET),
    ("/data/wallet.history", WALLET),
    ("/data/wallet.kind", WALLET),
    ("/data/wallet.network", WALLET),
    ("/data/wallet.attests", WALLET),
    ("/nonos/lock/record", SHELL),
    ("/data/shell/git-cred/0", SHELL),
    ("/run/shield", SHIELD),
    ("/run/shield/0123456789abcdef0123456789abcdef01234567/notes", SHIELD),
    ("/nonos/settings/values", POLICY),
    ("/nonos/setup/answers", SETUP),
    ("/nonos/consent/local.token", SETUP),
    ("/nonos/nsh/roles.anchor", NSH_ATTEST),
    ("/nonos/nsh/host.keys", NSH_ATTEST),
    ("/nonos/wifi/saved", NET_CORE),
    ("/nonos/ask/installed-software", SETTINGS_1),
];

/// Every op that names one path.
const ONE_PATH: [u16; 14] = [
    OP_OPEN,
    OP_STAT,
    OP_LIST,
    OP_MKDIR,
    OP_UNLINK,
    OP_RMDIR,
    OP_TRUNCATE,
    OP_CHMOD,
    OP_DIRSTAT,
    OP_STORE_PERSIST,
    OP_STORE_REMOVE,
    OP_STORE_INSTALL,
    OP_STORE_UNINSTALL,
    OP_JOURNAL_TOUCH,
];

/// Every op code the gate reads a path from, found by asking paths.rs of
/// each code, so an op added later is covered without editing this.
fn path_ops() -> Vec<u16> {
    (0..=u16::MAX).filter(|&op| super::paths::named(op, &pair("/"))[0].is_some()).collect()
}

#[test]
fn the_path_ops_found_include_every_one_known_today() {
    let found = path_ops();
    for op in ONE_PATH.iter().copied().chain([OP_RENAME, OP_COPY]) {
        assert!(found.contains(&op), "op {op} is not found as taking a path");
    }
}

#[test]
fn a_stranger_is_refused_every_path_op_on_every_owned_path() {
    boot();
    for op in path_ops() {
        for (path, _) in OWNED_PATHS {
            assert!(!gate(op, &pair(path), STRANGER), "op {op} on {path}");
            assert!(!gate(op, &two(path, "/tmp/x"), STRANGER), "op {op} from {path}");
            if matches!(op, OP_RENAME | OP_COPY) {
                assert!(!gate(op, &two("/tmp/x", path), STRANGER), "op {op} to {path}");
            }
        }
    }
}

#[test]
fn the_owner_is_served_every_op_on_its_own_paths() {
    boot();
    for (path, owner) in OWNED_PATHS {
        for op in ONE_PATH {
            assert!(gate(op, &pair(path), owner), "op {op} on {path} by its owner");
        }
    }
    // Any of the windows of the wallet owns its files.
    assert!(gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET_1));
}

#[test]
fn one_owner_does_not_reach_another_owners_tree() {
    boot();
    // The consent token is the wizard alone, not setup other readers'.
    for other in [POLICY, INSTALL, SHELL] {
        assert!(!gate(OP_OPEN, &pair("/nonos/consent/local.token"), other), "{other}");
        assert!(!gate(OP_UNLINK, &pair("/nonos/consent/local.token"), other), "{other}");
    }
    assert!(!gate(OP_OPEN, &pair("/nonos/lock/record"), WALLET));
    assert!(!gate(OP_OPEN, &pair("/data/wallet.words"), SHELL));
    assert!(!gate(OP_MKDIR, &pair("/run/shield"), SHELL));
    assert!(!gate(OP_OPEN, &pair("/data/shell/git-cred/0"), SHIELD));
    // The setup record is shared by the three that read or write it; the
    // settings record is policy alone.
    assert!(!gate(OP_OPEN, &pair("/nonos/settings/values"), SETUP));
    assert!(!gate(OP_OPEN, &pair("/nonos/settings/values"), INSTALL));
    for owner in [SETUP, POLICY, INSTALL] {
        assert!(gate(OP_STAT, &pair("/nonos/setup/answers"), owner));
        assert!(gate(OP_STAT, &pair("/nonos/setup/done"), owner));
    }
    assert!(!gate(OP_OPEN, &pair("/nonos/setup/answers"), SHELL));
    // The two ways of the operator on and off the machine reach the nsh records;
    // no other owner does.
    for owner in [TERMINAL, FILES_2] {
        assert!(gate(OP_OPEN, &pair("/nonos/nsh/roles.anchor"), owner));
        assert!(gate(OP_COPY, &two("/media/usb/roles", "/nonos/nsh/roles"), owner));
        assert!(gate(OP_COPY, &two("/nonos/nsh/enrol.doc", "/media/usb/enrol.doc"), owner));
    }
    for other in [WALLET, SHELL, SHIELD, POLICY, SETUP] {
        assert!(!gate(OP_OPEN, &pair("/nonos/nsh/roles.anchor"), other));
    }
    assert!(!gate(OP_OPEN, &pair("/nonos/settings/values"), NSH_ATTEST));
    // The saved networks: net.core joins with them, Settings and the setup
    // wizard keep them; the Terminal and the Files app do not reach them.
    for owner in [NET_CORE, SETTINGS_1, SETUP] {
        assert!(gate(OP_OPEN, &pair("/nonos/wifi/saved"), owner));
        assert!(gate(OP_MKDIR, &pair("/nonos/wifi"), owner));
    }
    for other in [TERMINAL, FILES_2, NSH_ATTEST, POLICY, WALLET, SHELL] {
        assert!(!gate(OP_OPEN, &pair("/nonos/wifi/saved"), other));
    }
    // The mark that asks setup again: Settings leaves it, the wizard reads
    // and clears it, and no other sender reaches it, policy and the
    // installer included.
    for owner in [SETTINGS_1, SETUP] {
        assert!(gate(OP_OPEN, &pair("/nonos/ask/installed-software"), owner));
        assert!(gate(OP_STORE_PERSIST, &pair("/nonos/ask/installed-software"), owner));
        assert!(gate(OP_MKDIR, &pair("/nonos/ask"), owner));
    }
    for other in [POLICY, INSTALL, NET_CORE, TERMINAL, FILES_2, SHELL, STRANGER] {
        assert!(!gate(OP_OPEN, &pair("/nonos/ask/installed-software"), other), "{other}");
        assert!(!gate(OP_MKDIR, &pair("/nonos/ask"), other), "{other}");
    }
}

#[test]
fn a_name_held_on_another_port_or_by_no_one_owns_nothing() {
    REGISTRY.with(|r| *r.borrow_mut() = vec![(b"app.nonos_wallet" as &[u8], WALLET, 9999)]);
    assert!(!gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET), "wrong port");
    REGISTRY.with(|r| r.borrow_mut().clear());
    assert!(!gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET), "name not held");
}

#[test]
fn the_kernel_client_reaches_everything_by_its_exact_pid_and_a_guest_does_not() {
    boot();
    for (path, _) in OWNED_PATHS {
        assert!(gate(OP_OPEN, &pair(path), 0), "{path}");
    }
    // The client of the kernel acting for a user is held to that user.
    let mut for_user = STRANGER.to_le_bytes().to_vec();
    for_user.extend(pair("/nonos/lock/record"));
    assert!(!served(OP_OPEN, &for_user, 0));
    // And acting for an owner, is that owner.
    let mut for_shell = SHELL.to_le_bytes().to_vec();
    for_shell.extend(pair("/nonos/lock/record"));
    assert!(served(OP_OPEN, &for_shell, 0));
    // A guest spawned for a Linux run has parent 0 but a pid of its own.
    assert!(!gate(OP_OPEN, &pair("/nonos/lock/record"), GUEST));
}

#[test]
fn spellings_that_normalize_into_a_tree_are_refused() {
    boot();
    for p in [
        "//data//wallet.vault",
        "/data/./wallet.words",
        "/./nonos/lock/record",
        "/run//shield/ab",
        "/nonos/lock/",
        "/data/shell/git-cred/",
    ] {
        assert!(!gate(OP_OPEN, &pair(p), STRANGER), "{p}");
    }
    // A spelling that does not normalize is refused by the gate itself, not
    // left to a handler that might fold `..` its own way.
    for p in ["/run/x/../shield/ab", "/data/x/../wallet.vault", "/nonos/../nonos/lock/record"] {
        assert!(!gate(OP_OPEN, &pair(p), STRANGER), "{p}");
        assert!(!gate(OP_RENAME, &two("/tmp/a", p), STRANGER), "mv into {p}");
    }
}

#[test]
fn look_alike_names_are_not_owned() {
    boot();
    for p in [
        "/data/wallet.vaultx",
        "/data/wallet.vault2/x",
        "/data/wallet.",
        "/data/wallet.other",
        "/nonos/locks",
        "/nonos/lockx/record",
        "/data/shell/git-credx",
        "/run/shields",
        "/run/shieldx/a",
    ] {
        assert!(gate(OP_OPEN, &pair(p), STRANGER), "{p}");
        assert!(owned::tree_of(p).is_none(), "{p}");
    }
}

#[test]
fn rename_and_copy_are_refused_both_into_and_out_of_a_tree() {
    boot();
    for op in [OP_RENAME, OP_COPY] {
        // Out: carrying an owned file away.
        assert!(!gate(op, &two("/data/wallet.words", "/tmp/w"), STRANGER));
        // In: planting a file where the owner will load it.
        assert!(!gate(op, &two("/tmp/evil", "/data/wallet.vault"), STRANGER));
        assert!(!gate(op, &two("/tmp/evil", "/nonos/lock/record"), STRANGER));
        assert!(!gate(op, &two("/tmp/evil", "/run/shield/ab/notes"), STRANGER));
        // Between two trees only the owner of both may.
        assert!(!gate(op, &two("/data/wallet.words", "/nonos/lock/record"), WALLET));
        // The owner moves its own files freely within its tree.
        assert!(gate(op, &two("/nonos/lock/record", "/nonos/lock/record.old"), SHELL));
    }
}

#[test]
fn a_directory_holding_a_tree_is_not_moved_copied_or_removed_and_none_is_moved_into_place() {
    boot();
    for (src, dst) in [("/run", "/x"), ("/data", "/y"), ("/nonos", "/z"), ("/", "/backup")] {
        assert!(!gate(OP_RENAME, &two(src, dst), STRANGER), "mv {src}");
        assert!(!gate(OP_COPY, &two(src, dst), STRANGER), "cp {src}");
        assert!(!gate(OP_RENAME, &two(src, dst), SHELL), "even an owner: mv {src}");
    }
    for dir in ["/run", "/data", "/data/shell", "/nonos", "/"] {
        assert!(!gate(OP_RMDIR, &pair(dir), STRANGER), "rmdir {dir}");
    }
    // A directory made elsewhere and moved to where a tree would appear.
    assert!(!gate(OP_RENAME, &two("/tmp/fake-run", "/run"), STRANGER));
    assert!(!gate(OP_COPY, &two("/tmp/fake", "/data/shell"), STRANGER));
    // A directory that holds no tree moves as before.
    assert!(gate(OP_RENAME, &two("/tmp/a", "/tmp/b"), STRANGER));
    assert!(gate(OP_RMDIR, &pair("/tmp"), STRANGER));
}

#[test]
fn the_shield_tree_cannot_be_squatted_before_the_shield_makes_it() {
    boot();
    let address = "/run/shield/0123456789abcdef0123456789abcdef01234567";
    assert!(!gate(OP_MKDIR, &pair("/run/shield"), STRANGER));
    assert!(!gate(OP_MKDIR, &pair(address), STRANGER));
    assert!(!gate(OP_OPEN, &pair(&format!("{address}/notes")), STRANGER));
    assert!(gate(OP_MKDIR, &pair("/run"), STRANGER), "making /run itself is not the tree");
    assert!(gate(OP_MKDIR, &pair("/run/shield"), SHIELD));
}

#[test]
fn no_file_is_made_or_cut_where_a_trees_parent_directory_must_be() {
    boot();
    for parent in ["/nonos", "/data/shell", "/nonos/", "/data/shell/"] {
        assert!(!gate(OP_OPEN, &pair(parent), STRANGER), "open {parent}");
        assert!(!gate(OP_TRUNCATE, &pair(parent), STRANGER), "truncate {parent}");
        // Not even the owner of its own tree makes a file there.
        assert!(!gate(OP_OPEN, &pair(parent), SHELL), "open {parent} by the shell");
    }
    // The parents are made as directories by many capsules, and stay so.
    for parent in ["/nonos", "/data/shell", "/run", "/data"] {
        assert!(gate(OP_MKDIR, &pair(parent), STRANGER), "mkdir {parent}");
    }
    // Files beside the trees are untouched.
    assert!(gate(OP_OPEN, &pair("/nonos/marketplace/index.bin"), STRANGER));
    assert!(gate(OP_OPEN, &pair("/data/notes.txt"), STRANGER));
}

#[test]
fn an_op_naming_no_path_and_a_payload_too_short_to_name_one_are_left_to_the_handler() {
    boot();
    assert!(gate(OP_READ, &[0u8; 8], STRANGER), "an fd op is held by the fd's owner instead");
    // A payload too short to hold a path names none; its handler refuses it
    // for the same shortness, as the Linux guard leaves it.
    for op in path_ops() {
        for short in [&[][..], &[1u8][..], &[1, 2, 3][..]] {
            assert!(served(op, short, STRANGER), "op {op} with {} bytes", short.len());
        }
    }
}

#[test]
fn an_owner_restarting_keeps_nothing_for_its_old_pid() {
    boot();
    assert!(gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET));
    // The wallet ended; its name is not held until the new one registers.
    REGISTRY.with(|r| r.borrow_mut().retain(|(n, _, _)| *n != b"app.nonos_wallet"));
    assert!(!gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET), "the old pid, name unheld");
    const NEW_WALLET: u32 = 140;
    REGISTRY.with(|r| r.borrow_mut().push((b"app.nonos_wallet", NEW_WALLET, 4734)));
    assert!(!gate(OP_OPEN, &pair("/data/wallet.vault"), WALLET), "the old pid, name re-held");
    assert!(gate(OP_OPEN, &pair("/data/wallet.vault"), NEW_WALLET));
}

// The store: no walk that starts outside an owned tree counts, sorts, caps
// or shows it, for anyone.

const WORDS: &str = "abandon ability able about above absent";

fn owned_store() -> Store {
    let mut s = Store::new();
    for d in ["/data", "/docs", "/nonos", "/nonos/lock", "/run", "/run/shield", "/run/shield/a1"] {
        s.mkdir(d, crate::files_fixture::PID).unwrap();
    }
    put(&mut s, "/data/wallet.words", WORDS.as_bytes());
    put(&mut s, "/data/wallet.vault", &[b'v'; 500]);
    put(&mut s, "/nonos/lock/record", &[b'r'; 64]);
    put(&mut s, "/run/shield/a1/notes", &[b'n'; 9]);
    put(&mut s, "/docs/a.txt", b"0123456789");
    s
}

const CALLER: u32 = 9;

fn caller_payload(rest: &[u8]) -> Vec<u8> {
    let mut p = CALLER.to_le_bytes().to_vec();
    p.extend_from_slice(rest);
    p
}

fn hits(s: &mut Store, query: &str, max: u32) -> u32 {
    let mut rest = SEARCH_CONTENT.to_le_bytes().to_vec();
    rest.extend_from_slice(&max.to_le_bytes());
    rest.push(query.len() as u8);
    rest.extend_from_slice(query.as_bytes());
    let payload = caller_payload(&rest);
    let req = Request { op: OP_SEARCH, flags: 0, request_id: 1, payload: &payload };
    let rx = search(s, req, CALLER);
    u32::from_le_bytes(rx[HDR_LEN + 4..HDR_LEN + 8].try_into().unwrap())
}

#[test]
fn a_capped_search_does_not_tell_a_decoy_from_an_owned_hit() {
    let mut s = owned_store();
    // The attack of NKA-2026-015 on the recovery words: a decoy that sorts
    // after /data holds the guess; a search capped at one hit comes back
    // empty exactly when an owned file matched first.
    let mut known = String::from("abandon");
    'grow: for _ in 0..WORDS.len() {
        for c in (0x20u8..0x7f).map(char::from) {
            let guess = format!("{known}{c}");
            put(&mut s, "/zzz-decoy", guess.as_bytes());
            if hits(&mut s, &guess, 1) == 0 {
                known = guess;
                continue 'grow;
            }
        }
        break;
    }
    assert_eq!(known, "abandon", "recovered {known:?} from the wallet's words");
    put(&mut s, "/zzz-decoy", b"abandon a");
    assert_eq!(hits(&mut s, "abandon a", 1), 1, "the decoy is the one hit");
}

fn stat_of(s: &mut Store, path: &str) -> (u32, u32, u64) {
    let mut rest = vec![path.len() as u8];
    rest.extend_from_slice(path.as_bytes());
    let payload = caller_payload(&rest);
    let req = Request { op: OP_DIRSTAT, flags: 0, request_id: 1, payload: &payload };
    let rx = dirstat(s, req, CALLER);
    let b = &rx[HDR_LEN + 4..];
    (
        u32::from_le_bytes(b[0..4].try_into().unwrap()),
        u32::from_le_bytes(b[4..8].try_into().unwrap()),
        u64::from_le_bytes(b[8..16].try_into().unwrap()),
    )
}

#[test]
fn directory_totals_outside_a_tree_leave_it_out_and_inside_count_it() {
    let mut s = owned_store();
    // /data holds two wallet files and nothing else a stranger may see.
    assert_eq!(stat_of(&mut s, "/data"), (0, 0, 0));
    // The root: /docs and its file, and the parents the trees sit in.
    let (files, _, bytes) = stat_of(&mut s, "/");
    assert_eq!((files, bytes), (1, 10), "the root sums only what is shown");
    // A walk that starts inside a tree, which only its owner reaches, counts it.
    assert_eq!(stat_of(&mut s, "/run/shield"), (1, 1, 9));
}

#[test]
fn listings_and_the_journal_leave_the_trees_out() {
    let mut s = owned_store();
    let names = crate::store::unit_tests::children_tests::names;
    let data = names(&s.list("/data", 4096, CALLER, None));
    assert!(data.iter().all(|n| owned::tree_of(n).is_none()), "{data:?}");
    let root = names(&s.list("/", 4096, CALLER, None));
    assert!(root.iter().all(|n| owned::tree_of(n).is_none()), "{root:?}");
    assert!(root.iter().any(|n| n == "/docs/a.txt"));
    // A listing inside the tree, which only its owner reaches, shows it.
    let lock = names(&s.list("/nonos/lock", 4096, CALLER, None));
    assert!(lock.contains(&"/nonos/lock/record".into()), "{lock:?}");
    // The recent-files cap counts only what it shows.
    s.journal_touch("/docs/a.txt");
    s.journal_touch("/data/wallet.words");
    assert_eq!(s.journal_list(1).iter().map(|(_, p)| *p).collect::<Vec<_>>(), ["/docs/a.txt"]);
}

/// The residual the guarded trees already carry (vfs_oracle_tests.rs
/// `usage_still_counts_the_guarded_trees`), kept passing on purpose: usage
/// sums every node, so usage less the visible root total is the owned
/// trees' size. It tells a stranger how large they are, not what they hold.
#[test]
fn usage_still_counts_the_owned_trees() {
    let mut s = owned_store();
    let (_, bytes, _) = s.usage();
    let (_, _, visible) = stat_of(&mut s, "/");
    assert_eq!(bytes - visible, (WORDS.len() + 500 + 64 + 9) as u64);
}

#[test]
fn the_gate_is_composed_as_these_proofs_play_it() {
    let gate = include_str!("../../capsule_vfs/src/server/fs_gate/refuse.rs");
    let start = gate.find("pub fn owned_refusal(").expect("owned_refusal moved");
    let body = &gate[start..gate[start..].find("\n}\n").map(|e| start + e).unwrap()];
    for part in [
        "split_first_chunk::<4>()",
        "None => (sender_pid, &[][..])",
        "reach::caller_of(sender_pid, named)",
        "caller == 0",
        "reach::owned_reaches(req.op, rest, normalize,",
        "owned::owns(tree, caller, |name| asks.owner(name))",
        "ENOENT",
    ] {
        assert!(body.contains(part), "owned_refusal no longer has {part:?}");
    }
    crate::tests::vfs_gate_tests::asked_before_any_handler("refusal(req,");
    crate::tests::vfs_gate_tests::asked_before_any_handler("owned_refusal(req,");
}

#[test]
fn the_owner_table_matches_the_manifests_and_the_owners_paths() {
    for (mk, line) in [
        (include_str!("../../capsule_wallet_nonos/Capsule.mk"), "service:4734:app.nonos_wallet"),
        (include_str!("../../capsule_wallet_nonos/Capsule.mk"), "service:4854:app.nonos_wallet.1"),
        (include_str!("../../capsule_wallet_nonos/Capsule.mk"), "service:4856:app.nonos_wallet.2"),
        (include_str!("../../capsule_desktop_shell/Capsule.mk"), "service:4410:desktop_shell"),
        (include_str!("../../capsule_shield/Capsule.mk"), "service:5012:nonos.shield"),
        (include_str!("../../capsule_policy/Capsule.mk"), "service:4108:policy"),
        (include_str!("../../capsule_setup_wizard/Capsule.mk"), "service:4794:app.setup_wizard"),
        (include_str!("../../capsule_install/Capsule.mk"), "service:4932:app.install"),
        (include_str!("../../capsule_nsh_attest/Capsule.mk"), "service:4486:nsh.attest"),
        (include_str!("../../capsule_terminal/Capsule.mk"), "service:4722:app.terminal"),
        (include_str!("../../capsule_terminal/Capsule.mk"), "service:4740:app.terminal.1"),
        (include_str!("../../capsule_terminal/Capsule.mk"), "service:4742:app.terminal.2"),
        (include_str!("../../capsule_terminal/Capsule.mk"), "service:4744:app.terminal.3"),
        (include_str!("../../capsule_file_manager/Capsule.mk"), "service:4724:app.file_manager"),
        (include_str!("../../capsule_file_manager/Capsule.mk"), "service:4858:app.file_manager.1"),
        (include_str!("../../capsule_file_manager/Capsule.mk"), "service:4860:app.file_manager.2"),
        (include_str!("../../capsule_net_core/Capsule.mk"), "service:4480:net.core"),
        (include_str!("../../capsule_settings/Capsule.mk"), "service:4728:app.settings"),
        (include_str!("../../capsule_settings/Capsule.mk"), "service:4834:app.settings.1"),
        (include_str!("../../capsule_settings/Capsule.mk"), "service:4836:app.settings.2"),
    ] {
        assert!(mk.contains(line), "manifest no longer declares {line}");
    }
    let named: Vec<(&[u8], u32)> = crate::store::owned::OWNED
        .iter()
        .flat_map(|t| t.owners.iter().map(|o| (o.name, o.port)))
        .collect();
    for (name, port) in [
        (b"app.nonos_wallet" as &[u8], 4734),
        (b"app.nonos_wallet.1", 4854),
        (b"app.nonos_wallet.2", 4856),
        (b"desktop_shell", 4410),
        (b"nonos.shield", 5012),
        (b"policy", 4108),
        (b"app.setup_wizard", 4794),
        (b"app.install", 4932),
        (b"nsh.attest", 4486),
        (b"app.terminal", 4722),
        (b"app.terminal.1", 4740),
        (b"app.terminal.2", 4742),
        (b"app.terminal.3", 4744),
        (b"app.file_manager", 4724),
        (b"app.file_manager.1", 4858),
        (b"app.file_manager.2", 4860),
        (b"net.core", 4480),
        (b"app.settings", 4728),
        (b"app.settings.1", 4834),
        (b"app.settings.2", 4836),
    ] {
        assert!(named.contains(&(name, port)));
    }
    // Every wallet file the wallet names is in the table.
    for src in [
        include_str!("../../capsule_wallet_nonos/src/wallet/vault/path.rs"),
        include_str!("../../capsule_wallet_nonos/src/wallet/publish/files.rs"),
    ] {
        for (at, _) in src.match_indices("\"/data/wallet.") {
            let rest = &src[at + 1..];
            let path = &rest[..rest.find('"').unwrap()];
            assert!(owned::tree_of(path).is_some(), "{path} is not in the owned table");
        }
    }
    assert!(include_str!("../../capsule_shield/src/ops/folder.rs").contains("\"/run/shield\""));
    assert!(include_str!("../../capsule_desktop_shell/src/server/lock/keep.rs")
        .contains("b\"/nonos/lock/record\""));
    assert!(include_str!("../../capsule_nsh_attest/src/store.rs")
        .contains("pub const DIR: &[u8] = b\"/nonos/nsh\";"));
    let ask = include_str!("../../policy_proto/src/setup_record/ask.rs");
    assert!(ask.contains("ASK_DIR: &[u8] = b\"/nonos/ask\";"));
    assert!(ask.contains("ASK_SOFTWARE_PATH: &[u8] = b\"/nonos/ask/installed-software\";"));
    let wifi = include_str!("../../nonos_wifi_client/src/saved/file.rs");
    assert!(wifi.contains("b\"/nonos/wifi\";") && wifi.contains("b\"/nonos/wifi/saved\";"));
}

/// nsh.attest writes its records for the boot and asks them kept only when
/// the boot keeps what is written: an amnesic boot refuses every persist,
/// and it had a hundred refusals of nsh.attest on the log in seconds.
#[test]
fn nsh_attest_asks_a_persist_only_of_a_boot_that_keeps() {
    let store = include_str!("../../capsule_nsh_attest/src/store.rs");
    let at = store.find("pub fn put(").expect("put");
    let body = &store[at..at + store[at..].find("\n}\n").expect("its end")];
    let keeping = body.find("mk_keeping()").expect("asks whether the boot keeps");
    assert!(keeping < body.find("vfs::persist(").expect("the persist"), "before the persist");
    assert!(body.find("vfs::write_file(").expect("the write") < keeping, "still written");
}
