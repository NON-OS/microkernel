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
//! attest names each blocking failure: a module whose report failed, with
//! the checks that failed, and a required module whose report never came.

use super::*;
use std::path::PathBuf;

fn tree(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nonos-attest-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn report(root: &Path, module: &str, body: serde_json::Value) {
    std::fs::create_dir_all(root.join(module)).unwrap();
    std::fs::write(root.join(module).join(format!("{module}-report.json")), body.to_string())
        .unwrap();
}

fn reasons(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("attest/ci-attestation.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["blocking_reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap().to_string())
        .collect()
}

fn required(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn a_required_module_with_no_report_is_named() {
    let root = tree("missing");
    report(&root, "build", serde_json::json!({"status": "pass", "blocking": true}));
    let st = run_with(root.to_str().unwrap(), &required(&["build", "runtime"])).unwrap();
    assert!(st == Status::Fail);
    let r = reasons(&root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].starts_with("runtime sent no report (runtime/runtime-report.json)"), "{}", r[0]);
    let md = std::fs::read_to_string(root.join("attest/summary.md")).unwrap();
    assert!(md.contains("- runtime sent no report"), "{md}");
}

#[test]
fn a_failed_blocking_module_is_named_with_its_failed_checks() {
    let root = tree("failed");
    report(
        &root,
        "trust-chain",
        serde_json::json!({"status": "fail", "blocking": true, "checks": [
            {"name": "trailers", "status": "fail", "detail": "3 committed trailers stale"},
            {"name": "manifests", "status": "pass", "detail": "ok"},
            {"name": "slow", "status": "skip", "detail": "not run"},
            {"name": "keys", "status": "fail", "detail": ""}
        ]}),
    );
    report(&root, "other", serde_json::json!({"status": "fail", "blocking": false}));
    let st = run_with(root.to_str().unwrap(), &required(&["trust-chain"])).unwrap();
    assert!(st == Status::Fail);
    assert_eq!(reasons(&root), ["trust-chain failed: trailers (3 committed trailers stale); keys"]);
}

#[test]
fn a_failed_module_that_names_no_check_says_so() {
    let root = tree("bare");
    report(&root, "build", serde_json::json!({"status": "fail", "blocking": true}));
    let st = run_with(root.to_str().unwrap(), &required(&["build"])).unwrap();
    assert!(st == Status::Fail);
    assert_eq!(reasons(&root), ["build failed, and its report names no failed check"]);
}

#[test]
fn a_gap_or_a_pass_blocks_nothing_and_no_reason_is_given() {
    let root = tree("clean");
    report(&root, "build", serde_json::json!({"status": "pass", "blocking": true}));
    report(
        &root,
        "trust-chain",
        serde_json::json!({"status": "gap", "blocking": true,
        "gaps": [{"what": "per-capsule field assertions", "needs": "decoded fields"}]}),
    );
    let st = run_with(root.to_str().unwrap(), &required(&["build", "trust-chain"])).unwrap();
    assert!(st == Status::Pass);
    assert!(reasons(&root).is_empty());
}
