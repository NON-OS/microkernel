// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::plan;
use std::path::Path;

fn vars(extra: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    let mut v = vec![("OUT_DIR".to_string(), Some("/u/out".to_string()))];
    v.extend(extra.iter().map(|(n, x)| (n.to_string(), x.map(str::to_string))));
    v
}

#[test]
fn the_plan_roots_the_script_at_its_unit_and_its_copy() {
    let deps = vars(&[("DEP_Z_ROOT", Some("/u/out/z")), ("DEP_Z_N", Some("3"))]);
    let p = plan(Path::new("/u"), &deps).unwrap();
    assert_eq!(p.cwd, Path::new("/u/pkg"));
    let set: Vec<(&str, &str)> = p.set.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
    let want = [("CARGO_MANIFEST_DIR", "/u/pkg"), ("CARGO_MANIFEST_PATH", "/u/pkg/Cargo.toml")];
    assert_eq!(set, [want[0], want[1], ("NONOS_FILE_ROOT", "/u")]);
}

#[test]
fn an_out_dir_elsewhere_or_a_dep_path_outside_is_refused() {
    let moved = [("OUT_DIR".to_string(), Some("/v/out".to_string()))];
    assert!(plan(Path::new("/u"), &moved).unwrap_err().ends_with("(EPERM)"));
    assert!(plan(Path::new("/u"), &[]).is_err());
    let why = plan(Path::new("/u"), &vars(&[("DEP_Z_ROOT", Some("/w/out"))])).unwrap_err();
    assert_eq!(why, "DEP_Z_ROOT: a path outside the root of the build script (EPERM)");
    assert!(plan(Path::new("/u"), &vars(&[("DEP_Z_ROOT", Some("/uu/out"))])).is_err());
    assert!(plan(Path::new("/u"), &vars(&[("OTHER", Some("/w"))])).is_ok());
}

#[test]
fn a_handed_value_with_dotdot_or_a_path_not_normal_is_refused() {
    for v in ["/u/../../etc", "/u/./x", "/u//x", "../x", "a/../../b", "x:/u/../etc"] {
        let why = plan(Path::new("/u"), &vars(&[("DEP_Z_ROOT", Some(v))])).unwrap_err();
        assert!(why.ends_with("(EPERM)"), "{v}");
    }
    let cargo_dep = vars(&[("CARGO_DEP_Z_ROOT", Some("/w/out"))]);
    assert!(plan(Path::new("/u"), &cargo_dep).is_err());
    assert!(plan(Path::new("/u"), &vars(&[("CARGO_DEP_Z_ROOT", Some("/u/out/z"))])).is_ok());
}
