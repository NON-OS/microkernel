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
//! The claim of a skill pack is graded here, not taken from the runs: each
//! held-out project counts only when its run shipped and its package passes
//! every sealed test again in the box. The hash of the pack is that of its MANIFEST,
//! and the MANIFEST names the CLAIM, the adapter and the examples by theirs.

use std::fs;
use std::path::Path;

use agent_forge::bench::{pack, Pack};
use agent_forge::forge::{run_project, Order};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;

use crate::project::{config, script, BAD, GOOD, KEY, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::sha256::sha256;

pub(super) const NAME: &str = "01-adder";

pub(super) fn hx(b: &[u8]) -> String {
    sha256(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// The adder as a one-project benchmark, run once with `coder` answers.
pub(super) fn setup(s: &Scratch, coder: &[&str], runs: &str) {
    let suite = s.path().join("suite").join(NAME);
    fs::create_dir_all(suite.join("tests/sealed")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(suite.join("GRADE"), "1\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(suite.join("PROMPT"), PROMPT).unwrap_or_else(|e| panic!("{e}"));
    fs::write(suite.join(SEALED), TEST).unwrap_or_else(|e| panic!("{e}"));
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let base = Tree::default();
    let order = Order { project: NAME, prompt: PROMPT, seals: &seals, approver: KEY, base: &base };
    let dir = s.path().join(runs).join(NAME);
    let _ =
        run_project(&mut script(coder), &mut HostKeyring::default(), &config(false), &dir, &order);
}

pub(super) fn packed(s: &Scratch) -> String {
    for (f, text) in [("a.gguf", "adapter"), ("b.gguf", "base"), ("ex.jsonl", "{}\n{}\n")] {
        fs::write(s.path().join(f), text).unwrap_or_else(|e| panic!("{e}"));
    }
    let at = |f: &str| s.path().join(f);
    let (adapter, base, examples, suite) =
        (at("a.gguf"), at("b.gguf"), at("ex.jsonl"), at("suite"));
    let (scored, baseline, out) = (at("scored"), at("baseline"), at("pack"));
    let p = Pack {
        out: &out,
        adapter: &adapter,
        base: &base,
        examples: &examples,
        suite: &suite,
        scored: &scored,
        baseline: &baseline,
        tools: &[],
    };
    pack(&p).unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_pack_claims_what_its_runs_show_and_is_named_by_its_manifest() {
    let s = Scratch::new("pack");
    setup(&s, &[GOOD], "scored");
    setup(&s, &[BAD, BAD, BAD], "baseline");
    let out = packed(&s);
    let (manifest, claim) =
        (read(&s.path().join("pack/MANIFEST")), read(&s.path().join("pack/CLAIM")));
    assert!(claim.contains("projects 1\n") && claim.contains("score 1\nbaseline 0\n"), "{claim}");
    assert!(
        claim.lines().last().is_some_and(|l| l.starts_with(NAME) && l.ends_with(" 1 0")),
        "{claim}"
    );
    assert!(claim.contains(&format!("adapter {}\n", hx(b"adapter"))), "{claim}");
    assert!(manifest.contains(&format!("claim CLAIM {}\n", hx(claim.as_bytes()))), "{manifest}");
    assert!(manifest.contains(&format!("examples examples.jsonl {} 2\n", hx(b"{}\n{}\n"))));
    assert!(out.ends_with(&format!(
        "package {}\nclaim   {}\n",
        hx(manifest.as_bytes()),
        hx(claim.as_bytes())
    )));
    assert_eq!(read(&s.path().join("pack/adapter.gguf")), "adapter");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_package_changed_after_it_shipped_does_not_count() {
    let s = Scratch::new("pack-changed");
    setup(&s, &[GOOD], "scored");
    setup(&s, &[GOOD], "baseline");
    fs::write(s.path().join("scored").join(NAME).join("package/tree/src/add.sh"), "echo 5\n")
        .unwrap_or_else(|e| panic!("{e}"));
    packed(&s);
    let claim = read(&s.path().join("pack/CLAIM"));
    assert!(claim.contains("score 0\nbaseline 1\n"), "{claim}");
}
