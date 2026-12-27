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

//! Links 1 and 6 written byte for byte as abi/receipt_chain.toml lays them
//! out (the sizes read from the toml itself), refused where the ABI says a
//! reader refuses, and written for a shipped project to agree with its run.

use std::fs;

use agent_forge::receipt::{link, results_body, tests_body, Origin, Ran, TestsLink};
use agent_graph::encode::graph_hash;
use agent_graph::parse;

use crate::project::{config, run, script, GOOD, SEALED};

/// The sizes of the fixed fields of `block` in the toml, in order.
fn sizes(block: &str) -> Vec<(String, usize)> {
    let toml =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../abi/receipt_chain.toml"))
            .unwrap_or_else(|e| panic!("{e}"));
    let start = toml.find(block).unwrap_or_else(|| panic!("no {block}"));
    let quoted = |l: &str, k: &str| {
        let at = l.find(&format!("{k} = \"")).map(|i| i + k.len() + 4)?;
        l[at..].split('"').next().map(str::to_string)
    };
    (toml[start + block.len()..].lines())
        .skip_while(|l| !l.contains("{name"))
        .take_while(|l| l.contains("{name"))
        .filter_map(|l| {
            let (name, ty) = (quoted(l, "name")?, quoted(l, "type")?);
            let n = match ty.as_str() {
                "u8" => 1,
                "u16" => 2,
                "u32" => 4,
                "u64" => 8,
                t => t.strip_prefix("u8[")?.strip_suffix(']')?.parse().ok()?,
            };
            Some((name, n))
        })
        .collect()
}

fn ran(path: &str, ran: bool, passed: bool) -> Ran<'_> {
    Ran { path, ran, passed, duration_ms: 7 }
}

#[test]
fn link_1_is_the_tomls_fields_in_order() {
    let t = TestsLink {
        origin: Origin::TaskGraph,
        graph_hash: [1; 32],
        prompt_hash: [2; 32],
        seal_root: [3; 32],
        seal_count: 2,
        approved_ms: 0x0102_0304_0506_0708,
    };
    let b = tests_body(&t).unwrap_or_else(|e| panic!("{e}"));
    let fields = sizes("[links.tests]");
    assert_eq!(
        fields.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(),
        ["origin", "graph_hash", "prompt_hash", "seal_root", "seal_count", "approved_ms"]
    );
    assert_eq!(b.len(), fields.iter().map(|f| f.1).sum::<usize>());
    assert_eq!((b[0], b[1], b[33], b[65]), (0, 1, 2, 3));
    assert_eq!(&b[97..99], &[2, 0]);
    assert_eq!(&b[99..], &0x0102_0304_0506_0708u64.to_le_bytes());
    let l = link(1, &b).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(&l[..8], &[1, 0, 0, 0, 107, 0, 0, 0]);
}

#[test]
fn link_6_lists_each_test_once_and_never_shows_an_unrun_test_as_passed() {
    let outcomes = [ran("tests/sealed/a.py", true, true), ran("tests/sealed/b.py", false, true)];
    let b = results_body([4; 32], [0; 32], [5; 16], (0, 9), &outcomes)
        .unwrap_or_else(|e| panic!("{e}"));
    let fixed: usize = sizes("[links.results]").iter().map(|f| f.1).sum();
    let each: usize = sizes("outcome = [").iter().map(|f| f.1).sum();
    let paths: usize = outcomes.iter().map(|o| 2 + o.path.len()).sum();
    assert_eq!(b.len(), fixed + 2 * each + paths);
    assert_eq!(&b[96..98], &[2, 0], "the count");
    let first = 98 + 2 + 17;
    assert_eq!((b[first], &b[first + 1..first + 5]), (1, &7u32.to_le_bytes()[..]));
    assert_eq!(b[b.len() - 5], 2, "a test that did not run is not run, not a pass");

    let twice = [ran("tests/sealed/a.py", true, true), ran("tests/sealed/a.py", true, true)];
    assert!(results_body([0; 32], [0; 32], [0; 16], (0, 0), &twice).is_err());
    let backwards = [ran("tests/sealed/b.py", true, true), ran("tests/sealed/a.py", true, true)];
    assert!(results_body([0; 32], [0; 32], [0; 16], (0, 0), &backwards).is_err());
    let long = "t".repeat(1025);
    assert!(results_body([0; 32], [0; 32], [0; 16], (0, 0), &[ran(&long, true, true)]).is_err());
    let many: Vec<String> = (0..257).map(|i| format!("t{i:03}")).collect();
    let many: Vec<Ran> = many.iter().map(|p| ran(p, true, true)).collect();
    assert!(results_body([0; 32], [0; 32], [0; 16], (0, 0), &many).is_err());
    assert!(link(6, &vec![0; (1 << 20) + 1]).is_err());
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shipped_projects_links_1_and_6_are_written_from_its_run() {
    let (outcome, s) = run(&mut script(&[GOOD]), &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let dir = s.path().join("run");
    let g = parse(&fs::read(dir.join("graph.txt")).unwrap_or_default())
        .unwrap_or_else(|e| panic!("{}", e.why));
    let one = fs::read(dir.join("package/link-1.nrc")).unwrap_or_default();
    assert_eq!((&one[..2], one.len()), (&[1u8, 0][..], 8 + 107));
    assert_eq!(&one[9..41], &graph_hash(&g));
    assert_eq!(&one[41..73], &g.prompt);
    let six = fs::read(dir.join("package/link-6.nrc")).unwrap_or_default();
    assert_eq!(&six[..2], &[6, 0]);
    assert_eq!(&six[8..40], &one[73..105], "link 6's seal root is link 1's");
    let nevl = fs::read(dir.join("log.nevl")).unwrap_or_default();
    assert_eq!(&six[72..88], &nevl[8..24], "the event log that covers the run");
    let path = 8 + 98 + 2;
    assert_eq!(&six[path..path + SEALED.len()], SEALED.as_bytes());
    assert_eq!(six[path + SEALED.len()], 1, "the sealed test passed on the shipped tree");
}
