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

//! The test run of a juror, in the box: hidden tests from a vault run on
//! the solution of each claim, a claim passing only when every test file
//! passes, and tests no runner takes, or a set that is not one, the fault
//! of the poster.

use std::fs;

use agent_forge::forge::JuryRun;
use nonos_hash::sha256;
use nonos_marketplace_abi::Keccak;
use nonos_nox_work::files::pack;
use nonos_nox_work::jury_judge::{judge, Bounty, Claim, Judged, Runner, Seal, SEAL_FAILED};
use nonos_nox_work::vault::seal_vault;
use sha3::{Digest, Keccak256};

use crate::scratch::Scratch;

struct K;

impl Keccak for K {
    fn keccak256(&self, data: &[u8]) -> [u8; 32] {
        Keccak256::digest(data).into()
    }
}

/// Two hidden test files, each running add.sh of the solution.
fn tests() -> Vec<u8> {
    let add = b"test \"$(sh add.sh 2 3)\" = 5\n";
    let again = b"test \"$(sh add.sh 40 2)\" = 42\n";
    pack(&[("test_add.sh", add), ("test_again.sh", again)]).unwrap()
}

fn solution(body: &str) -> Vec<u8> {
    pack(&[("add.sh", body.as_bytes())]).unwrap()
}

fn runner(s: &Scratch) -> JuryRun<'_> {
    fs::create_dir_all(s.path()).unwrap_or_else(|e| panic!("{e}"));
    JuryRun { work: s.path(), tools: &[] }
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_solution_passes_only_every_test() {
    let s = Scratch::new("jury-run");
    let r = runner(&s);
    assert_eq!(r.run(&tests(), &solution("echo $(($1 + $2))\n")), Some(true));
    assert_eq!(r.run(&tests(), &solution("echo 5\n")), Some(false), "one of two");
    assert_eq!(r.run(&tests(), b"not a set"), Some(false), "not a set");
    let writes = solution("echo $(($1 + $2)); echo x > cache\n");
    assert_eq!(r.run(&tests(), &writes), Some(true));
    assert!(!s.path().join("jury/tree/cache").exists(), "the worktree is read-only");
}

#[test]
fn tests_no_runner_takes_are_owed_by_the_poster() {
    let s = Scratch::new("jury-tests");
    let r = runner(&s);
    assert!(r.tests_ok(&tests()));
    assert!(!r.tests_ok(&pack(&[]).unwrap()), "no tests");
    assert!(!r.tests_ok(&pack(&[("notes.txt", b"x")]).unwrap()), "no runner");
    assert!(!r.tests_ok(b"not a set"));
    let unrun = pack(&[("notes.txt", b"x")]).unwrap();
    assert_eq!(r.run(&unrun, &solution("echo 5\n")), None, "a file that never ran decides nothing");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_juror_votes_from_the_run() {
    let s = Scratch::new("jury-vote");
    let (id, key) = ([0xb0; 32], [0x6b; 32]);
    let v = seal_vault(&K, &id, &key, &tests()).unwrap();
    let bounty = Bounty { id, vault_commit: v.commit, vault: Some((v.hash, &v.ciphertext)) };
    let (good, bad) = (solution("echo $(($1 + $2))\n"), solution("echo 5\n"));
    let claim = |b: &[u8]| Claim { proof_hash: Some(sha256(b)), solution: None };
    let claims = [
        Claim { solution: Some(&bad), ..claim(&bad) },
        Claim { solution: Some(&good), ..claim(&good) },
        Claim { proof_hash: None, solution: Some(&good) },
    ];
    let vote = judge(&K, &bounty, Seal::Key(key), &claims, &runner(&s), true);
    assert_eq!(vote, Judged::Vote(0b010));
    let junk = seal_vault(&K, &id, &key, &pack(&[("notes.txt", b"x")]).unwrap()).unwrap();
    let owed = Bounty { id, vault_commit: junk.commit, vault: Some((junk.hash, &junk.ciphertext)) };
    let vote = judge(&K, &owed, Seal::Key(key), &claims, &runner(&s), true);
    assert_eq!(vote, Judged::Vote(SEAL_FAILED));
}
