// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The vendored crates of ripgrep against its Cargo.lock: every package
//! the lock takes from crates.io is in vendor/NAME-VERSION, and the
//! .cargo-checksum.json there names the sha256 the lock pins. cargo builds
//! from that directory alone (.cargo/config.toml) and asks no network.

use std::path::Path;

/// The value of `key = "..."` on `line`.
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim();
    rest.strip_prefix('"')?.strip_suffix('"')
}

/// (name, version, checksum) of every registry package of `lock`.
fn packages(lock: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for block in lock.split("[[package]]").skip(1) {
        let (mut name, mut version, mut sum) = (None, None, None);
        for line in block.lines() {
            name = name.or_else(|| value(line, "name"));
            version = version.or_else(|| value(line, "version"));
            sum = sum.or_else(|| value(line, "checksum"));
        }
        if let (Some(n), Some(v), Some(s)) = (name, version, sum) {
            out.push((n.to_string(), v.to_string(), s.to_string()));
        }
    }
    out
}

pub fn check(krate: &Path) -> Result<String, String> {
    let lock = std::fs::read_to_string(krate.join("Cargo.lock"))
        .map_err(|e| format!("Cargo.lock: {e}"))?;
    let config = std::fs::read_to_string(krate.join(".cargo/config.toml"))
        .map_err(|e| format!(".cargo/config.toml: {e}"))?;
    if !config.contains("replace-with = \"vendored-sources\"") {
        return Err(".cargo/config.toml does not send crates.io to the vendored copy".into());
    }
    let all = packages(&lock);
    if all.is_empty() {
        return Err("Cargo.lock names no crates.io package".into());
    }
    for (name, version, sum) in &all {
        let dir = krate.join("vendor").join(format!("{name}-{version}"));
        let stamp = std::fs::read_to_string(dir.join(".cargo-checksum.json"))
            .map_err(|e| format!("{name} {version} is not vendored: {e}"))?;
        if !stamp.contains(&format!("\"package\":\"{sum}\"")) {
            return Err(format!("{name} {version}: not the checksum of Cargo.lock"));
        }
    }
    Ok(format!("{} packages, each at the checksum of Cargo.lock", all.len()))
}
