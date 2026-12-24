// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the steps build for and with. On NONOS every value comes from the
//! carried toolchain under the work directory (rust/): its sysroot and the
//! start object a program of x86_64-nonos-user links. The Linux reference
//! (test/host.sh) names each in the environment instead.

use std::path::{Path, PathBuf};

/// The target of a program a step builds, by default the NONOS user target
/// the carried sysroot holds std for.
pub const TARGET: &str = "x86_64-nonos-user";
/// The triple rustc itself runs as, whose programs (the build scripts of
/// cargo) are linked by ld.lld in rustc-test, named as the rust-lld of the
/// sysroot, with the start files of the NONOS C library the sysroot holds.
const HOST: &str = "x86_64-unknown-linux-musl";

#[derive(Clone)]
pub struct Config {
    pub target: String,
    pub sysroot: Option<PathBuf>,
    pub rustflags: Vec<String>,
    pub host_flags: Vec<String>,
}

fn var(name: &str) -> Result<Option<String>, String> {
    match std::env::var(name) {
        Ok(v) => Ok(Some(v)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!("{name} is not UTF-8")),
    }
}

impl Config {
    /// The values of the environment, else those of the toolchain carried
    /// under `work`/rust, which alone gives the sysroot.
    pub fn with_toolchain(work: Option<&Path>) -> Result<Config, String> {
        let sysroot = work.map(|w| w.join("rust")).filter(|r| r.is_dir());
        let target = var("RUSTC_TEST_TARGET")?.unwrap_or_else(|| TARGET.to_string());
        let rustflags = match (var("RUSTC_TEST_RUSTFLAGS")?, &sysroot) {
            (Some(f), _) => f.split_whitespace().map(str::to_string).collect(),
            (None, Some(root)) if target == TARGET => {
                let rt = runtime_object(root);
                vec![format!("-Clink-arg={}", rt.display())]
            }
            (None, _) => Vec::new(),
        };
        let host_flags = sysroot.as_deref().map_or_else(Vec::new, host_flags);
        Ok(Config { target, sysroot, rustflags, host_flags })
    }

    /// The rustflags as cargo takes them in CARGO_ENCODED_RUSTFLAGS.
    pub fn encoded_rustflags(&self) -> String {
        self.rustflags.join("\u{1f}")
    }
}

/// The linker of a build script, from the sysroot at `root` alone, never
/// from the environment.
fn host_flags(root: &Path) -> Vec<String> {
    let lld = root.join("lib/rustlib").join(HOST).join("bin/rust-lld");
    vec![format!("-Clinker={}", lld.display()), "-Clinker-flavor=ld.lld".to_string()]
}

/// The flag a command naming the NONOS user target lacks, if any: rustc
/// loads a target spec from a file only under `-Zunstable-options`, and
/// cargo never sets it.
pub fn spec_flag(args: &[String]) -> Option<&'static str> {
    let named = args.windows(2).any(|w| matches!(w, [a, b] if a == "--target" && b == TARGET))
        || args.iter().any(|a| a.strip_prefix("--target=") == Some(TARGET));
    let given = args.iter().any(|a| a == "-Zunstable-options")
        || args.windows(2).any(|w| matches!(w, [a, b] if a == "-Z" && b == "unstable-options"));
    (named && !given).then_some("-Zunstable-options")
}

/// The runtime object a program of the NONOS user target links, in the
/// sysroot at `root`: the one link argument rustc-test sets.
pub fn runtime_object(root: &Path) -> PathBuf {
    root.join("lib/rustlib").join(TARGET).join("lib/nonos_rt.o")
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
