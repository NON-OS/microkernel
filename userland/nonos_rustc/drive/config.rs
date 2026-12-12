// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the steps build for and with. On NONOS every value comes from the
//! carried toolchain under the work directory (rust/): its sysroot, its
//! cargo, and the start object a program of x86_64-nonos-user links. The
//! Linux reference (test/host.sh) names each in the environment instead.

use std::path::{Path, PathBuf};

/// The target of a program a step builds, by default the NONOS user target
/// the carried sysroot holds std for.
const TARGET: &str = "x86_64-nonos-user";
/// The triple rustc itself runs as, whose programs (the build scripts of
/// cargo) are linked by the carried rust-lld with the start files of the
/// NONOS C library the sysroot holds: NONOS has no cc to link them.
const HOST: &str = "x86_64-unknown-linux-musl";

pub struct Config {
    pub target: String,
    pub sysroot: Option<PathBuf>,
    pub cargo: PathBuf,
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
    /// The values of the wrapper cargo starts, from `prog`, its argv[1],
    /// alone: the RUSTC the runner set names the sysroot (steps.rs). No
    /// variable is read, as a build script sets any variable of the compile
    /// of its own package with cargo::rustc-env.
    pub fn for_wrapper(prog: &str) -> Config {
        let sysroot = crate::confine::env::sysroot(prog);
        let host_flags = sysroot.as_deref().map_or_else(Vec::new, host_flags);
        let (target, cargo) = (TARGET.to_string(), PathBuf::from("cargo"));
        Config { target, sysroot, cargo, rustflags: Vec::new(), host_flags }
    }

    /// The values of the environment, else those of the toolchain carried
    /// under `work`/rust, which alone gives the sysroot.
    pub fn with_toolchain(work: Option<&Path>) -> Result<Config, String> {
        let carried = work.map(|w| w.join("rust")).filter(|r| r.is_dir());
        let target = var("RUSTC_TEST_TARGET")?.unwrap_or_else(|| TARGET.to_string());
        let sysroot = carried.clone();
        let cargo = match (var("RUSTC_TEST_CARGO")?, &carried) {
            (Some(c), _) => PathBuf::from(c),
            (None, Some(r)) => r.join("bin/cargo"),
            (None, None) => PathBuf::from("cargo"),
        };
        let rustflags = match (var("RUSTC_TEST_RUSTFLAGS")?, &sysroot) {
            (Some(f), _) => f.split_whitespace().map(str::to_string).collect(),
            (None, Some(root)) if target == TARGET => {
                let rt = runtime_object(root);
                vec![format!("-Clink-arg={}", rt.display())]
            }
            (None, _) => Vec::new(),
        };
        let host_flags = sysroot.as_deref().map_or_else(Vec::new, host_flags);
        Ok(Config { target, sysroot, cargo, rustflags, host_flags })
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

/// The runtime object a program of the NONOS user target links, in the
/// sysroot at `root`: the one link argument rustc-test sets.
pub fn runtime_object(root: &Path) -> PathBuf {
    root.join("lib/rustlib").join(TARGET).join("lib/nonos_rt.o")
}
