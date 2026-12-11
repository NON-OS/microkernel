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

//! Exercise the device command over bounded, ordinary input and refusal cases.

use nonos_proof_abi::DEVICE_HEAD;
use nonos_proof_verify::{cli, MAX_ENTRY};
use serde_json::Value;

fn invoke(args: &[&str], entry: &[u8]) -> (i32, Value) {
    let args = ["device", "--json"]
        .into_iter()
        .chain(args.iter().copied())
        .map(str::to_string)
        .collect::<Vec<_>>();
    let out = cli(&args, &|name| match name {
        "entry" | "--entry" => Ok(entry.to_vec()),
        "root" => Ok(vec![0; 32]),
        _ => Err("absent input".into()),
    });
    let report: Value = serde_json::from_str(&out.stdout).expect("v1 report");
    assert_eq!(report["version"], 1);
    assert_eq!(report["exit_code"], out.code);
    assert_eq!(report["mode"], "device");
    assert_eq!(report["release"], false);
    (out.code, report)
}

fn entry() -> Vec<u8> {
    let mut entry = vec![0; DEVICE_HEAD + 1];
    entry[..8].copy_from_slice(b"NZKDPRF1");
    entry[104] = 1;
    entry[124] = 1;
    entry[188] = 1;
    entry
}

#[test]
fn refusal_reports_distinguish_format_constraint_and_proof() {
    let entry = entry();
    let (code, report) = invoke(&["entry"], &entry);
    assert_eq!(code, 1);
    assert_eq!(report["results"][0]["stage"], "device-proof");
    assert_eq!(report["results"][0]["device"]["depth"], 1);
    let nonce = "00".repeat(32);
    let (code, report) = invoke(&["--nonce", &nonce, "entry"], &entry);
    assert_eq!(code, 1);
    assert_eq!(report["results"][0]["stage"], "nonce");
    let (code, report) = invoke(&["entry"], &entry[..DEVICE_HEAD]);
    assert_eq!(code, 2);
    assert_eq!(report["results"][0]["reason"], "invalid NZKDPRF1 device entry");
    assert_eq!(report["results"][0]["device"], Value::Null);
    let (code, report) = invoke(&["entry"], &vec![0; MAX_ENTRY + 1]);
    assert_eq!(code, 2);
    assert!(report["results"][0]["reason"].as_str().expect("reason").contains("larger"));
}

#[test]
fn device_prepare_failure_never_checks_or_hides_an_entry() {
    let entry = entry();
    for args in [
        vec!["--boot-root", "missing", "entry"],
        vec!["--nonce", "broken", "entry"],
        vec!["--boot-root", "root", "--boot-root", "root", "entry"],
        vec!["--allow-dev", "entry"],
        vec![],
    ] {
        let (code, report) = invoke(&args, &entry);
        assert_eq!(code, 2);
        assert_eq!(report["results"], Value::Array(Vec::new()));
    }
    let (code, report) = invoke(&["--", "--entry"], &entry);
    assert_eq!(code, 1);
    assert_eq!(report["results"][0]["entry"], "--entry");
}

#[test]
fn the_text_report_names_the_decoded_public_statement() {
    let args = ["device".into(), "entry".into()];
    let entry = entry();
    let out = cli(&args, &|_| Ok(entry.clone()));
    assert_eq!(out.code, 1);
    for line in ["boot root", "kernel root", "device root", "depth 1", "scope", "context", "tag"] {
        assert!(out.stdout.lines().any(|text| text.trim_start().starts_with(line)), "{line}");
    }
    assert!(out.stdout.contains("development root, not a release"));
}
