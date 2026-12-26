// supply-chain: advisories, license/ban policy, duplicate surface, submodule pin
// integrity, SBOM, reproducibility. Real tools invoked from Rust; missing
// tooling and the heavy repro lane become explicit gaps.

use crate::report::{Report, Status};
use crate::sh::{capture, capture_stdout, have, run_logged};
use std::path::Path;

pub fn run(root: &str) -> std::io::Result<Status> {
    let mut rpt = Report::new("supply-chain", true);
    let out = Path::new(root).join("supply-chain");
    std::fs::create_dir_all(&out)?;

    // advisories, over every lock a shipped or sealed artifact is built from:
    // the kernel's, the loader's, each capsule's, the Linux userland tools'
    // and the host tools that sign, enroll and pack. The list is the one the
    // bill of materials reads (`nix build .#lock-files`, tools/nix/default.nix
    // lockFiles), passed in NONOS_LOCK_FILES. Unsound and yanked crates fail
    // the scan as they fail cargo-deny under deny.toml.
    if have("cargo-audit") {
        let locks = match std::env::var("NONOS_LOCK_FILES") {
            Ok(list) if !list.trim().is_empty() => read_lock_list(&list)?,
            _ => {
                rpt.gap(
                    "advisory scan scope",
                    "NONOS_LOCK_FILES unset: only the kernel and loader locks were scanned; \
                     pass the list `nix build .#lock-files` writes",
                );
                FALLBACK_LOCKS.iter().map(|s| s.to_string()).collect()
            }
        };
        let dir = out.join("advisories");
        std::fs::create_dir_all(&dir)?;
        for (i, lock) in locks.iter().enumerate() {
            let name = format!("cargo-audit:{lock}");
            if !Path::new(lock).is_file() {
                rpt.check(&name, Status::Fail, "listed lock file is not in the tree");
                continue;
            }
            // The first scan fetches the advisory database; the rest read it.
            let mut args = vec![
                "audit",
                "--json",
                "--deny",
                "unsound",
                "--deny",
                "yanked",
                "-f",
                lock.as_str(),
            ];
            if i > 0 {
                args.push("--no-fetch");
            }
            for (_, id, _) in UNREACHED.iter().filter(|(l, _, _)| *l == lock.as_str()) {
                args.extend(["--ignore", *id]);
            }
            let (ok, s) = capture("cargo", &args);
            let file = if lock == "Cargo.lock" {
                out.join("advisory-report.json")
            } else {
                dir.join(format!(
                    "{}.json",
                    lock.trim_end_matches("/Cargo.lock").replace('/', "__")
                ))
            };
            std::fs::write(&file, &s)?;
            rpt.check(&name, st(ok), "cargo audit --deny unsound --deny yanked");
        }
    } else {
        rpt.check("cargo-audit", Status::Gap, "cargo-audit not installed");
        rpt.gap("advisory scan", "nonos-setup must install cargo-audit (tools: audit)");
    }

    // license + ban policy
    if have("cargo-deny") {
        let ok = run_logged("cargo", &["deny", "check"], &out.join("cargo-deny.txt"));
        rpt.check("cargo-deny", st(ok), "cargo deny check against deny.toml");
    } else {
        rpt.check("cargo-deny", Status::Gap, "cargo-deny not installed");
        rpt.gap("license/ban policy", "nonos-setup must install cargo-deny (tools: deny)");
    }

    // duplicate / high-risk dependency surface
    run_logged("cargo", &["tree", "--workspace", "--duplicates"], &out.join("dep-duplicates.txt"));
    rpt.check("dep-duplicates", Status::Pass, "duplicate dependency report captured");

    // submodule pin integrity
    let (_, status) = capture_stdout("git", &["submodule", "status", "--recursive"]);
    let mut bad = false;
    let mut subs: Vec<serde_json::Value> = Vec::new();
    for line in status.lines() {
        if line.is_empty() {
            continue;
        }
        let flag = line.chars().next().unwrap_or(' ');
        let state = match flag {
            '+' => "ahead-of-pin",
            '-' => "uninitialized",
            'U' => "merge-conflict",
            _ => "clean",
        };
        if matches!(flag, '+' | '-' | 'U') {
            bad = true;
        }
        let mut it = line[1..].split_whitespace();
        let sha = it.next().unwrap_or("");
        let path = it.next().unwrap_or("");
        subs.push(serde_json::json!({ "path": path, "sha": sha, "state": state }));
    }
    std::fs::write(
        out.join("submodule-report.json"),
        serde_json::to_string_pretty(&serde_json::json!({ "submodules": subs })).unwrap(),
    )?;
    rpt.check(
        "submodule-pins",
        if bad { Status::Fail } else { Status::Pass },
        "submodules on committed pins",
    );

    // SBOM
    if have("cargo-cyclonedx") {
        let ok = run_logged("cargo", &["cyclonedx", "--format", "json"], &out.join("sbom.log"));
        rpt.check("sbom", st(ok), "CycloneDX SBOM");
    } else {
        rpt.check("sbom", Status::Fail, "cargo-cyclonedx not installed");
    }

    // reproducibility: the double-build hash compare runs in the nightly lane.
    std::fs::write(
        out.join("reproducibility-report.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "source_date_epoch": std::env::var("SOURCE_DATE_EPOCH").unwrap_or_else(|_| "unset".into()),
            "note": "bit-for-bit double-build comparison runs in the nightly lane",
        }))
        .unwrap(),
    )?;
    // The double build is its own module: ci-reproducible builds on three
    // machines and `nonos-verify reproducible` compares their manifests.
    let wired = std::fs::read_to_string(".github/workflows/ci-reproducible.yml")
        .is_ok_and(|w| w.contains("nonos-verify reproducible"));
    rpt.check(
        "reproducibility-gate",
        if wired { Status::Pass } else { Status::Gap },
        "double build compared by nonos-verify reproducible (ci-reproducible)",
    );

    rpt.finish(root)
}

// The boot chain's own locks, scanned even when no list is given: the kernel
// and the UEFI loader each have one.
const FALLBACK_LOCKS: &[&str] = &["Cargo.lock", "nonos-bootloader/Cargo.lock"];

/// Advisories a lock lists for a crate no shipped build compiles, which no
/// release the lock's owner accepts has fixed: (lock, advisory, why). Each is
/// passed over for that lock alone, so the same advisory anywhere else still
/// fails the scan. A row goes when its condition does.
const UNREACHED: &[(&str, &str, &str)] = &[
    // grex 1.4.6, its latest release, asks for pyo3 ^0.27; the fix is 0.29.
    // pyo3 is behind grex's `python` feature, which neither build turns on.
    (
        "userland/upstream-src/grex/Cargo.lock",
        "RUSTSEC-2026-0176",
        "pyo3: grex's off `python` feature",
    ),
    (
        "userland/upstream-src/grex/Cargo.lock",
        "RUSTSEC-2026-0177",
        "pyo3: grex's off `python` feature",
    ),
    // Every tokei release through 15.0.0 asks for git2 ^0.19; the fix is
    // 0.20.4. git2 is a dev-dependency of tokei's own tests.
    (
        "userland/upstream-src/tokei/Cargo.lock",
        "RUSTSEC-2026-0008",
        "git2: tokei's test-only dev-dependency",
    ),
    (
        "userland/upstream-src/tokei/Cargo.lock",
        "RUSTSEC-2026-0183",
        "git2: tokei's test-only dev-dependency",
    ),
    (
        "userland/upstream-src/tokei/Cargo.lock",
        "RUSTSEC-2026-0184",
        "git2: tokei's test-only dev-dependency",
    ),
    // The pinned toolchain's library/Cargo.lock, byte for byte (tools/nix/
    // checks.nix holds it so). rand is a dev-dependency of std's own test
    // crates (alloctests, coretests), never linked into std; it goes when the
    // toolchain pin moves.
    ("tools/nix/rust-src.Cargo.lock", "RUSTSEC-2026-0097", "rand: std's test crates only"),
    // DarkFi's app (tools/nix/sources/darkfi-app-build.sh) at v0.5.0 asks for
    // tor-dirmgr 0.29 on Android and Windows alone, so its rusqlite, rsa and
    // dalek 4 are in the lock but in no build for x86_64-unknown-linux-musl.
    // None has a fix that 0.29 takes: rusqlite 0.32 pins libsqlite3-sys
    // 0.30, rsa has no 0.9 fix, dalek's is 5.1.
    (
        "tools/nix/locks/darkfi-app-0.5.0.Cargo.lock",
        "RUSTSEC-2026-0620",
        "curve25519-dalek: tor-dirmgr's, Android and Windows only",
    ),
    (
        "tools/nix/locks/darkfi-app-0.5.0.Cargo.lock",
        "RUSTSEC-2026-0459",
        "libsqlite3-sys: tor-dirmgr's, Android and Windows only",
    ),
    (
        "tools/nix/locks/darkfi-app-0.5.0.Cargo.lock",
        "RUSTSEC-2023-0071",
        "rsa: tor-dirmgr's, Android and Windows only",
    ),
    // atty 0.2.14, the last release, is built through structopt's clap 2;
    // its unaligned read is in the Windows console code alone.
    (
        "tools/nix/locks/darkfi-app-0.5.0.Cargo.lock",
        "RUSTSEC-2021-0145",
        "atty: its Windows code alone",
    ),
];

fn read_lock_list(path: &str) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(path)?;
    let mut locks: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !locks.iter().any(|l| l == line) {
            locks.push(line.to_string());
        }
    }
    for must in FALLBACK_LOCKS {
        if !locks.iter().any(|l| l == must) {
            locks.insert(0, must.to_string());
        }
    }
    Ok(locks)
}

fn st(ok: bool) -> Status {
    if ok {
        Status::Pass
    } else {
        Status::Fail
    }
}

#[cfg(test)]
mod tests {
    use super::UNREACHED;
    use std::path::Path;

    #[test]
    fn every_passed_over_advisory_names_a_lock_in_the_tree_and_a_reason() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (lock, id, why) in UNREACHED {
            assert!(root.join(lock).is_file(), "{lock}: not in the tree");
            assert!(id.starts_with("RUSTSEC-"), "{lock}: {id} is not an advisory");
            assert!(!why.trim().is_empty(), "{lock} {id}: no reason given");
        }
    }

    /// Each reason opens with the crate it passes over, and that crate is
    /// still in its lock: when the lock moves past it, the entry goes too.
    #[test]
    fn every_passed_over_crate_is_still_in_its_lock() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (lock, id, why) in UNREACHED {
            let text = std::fs::read_to_string(root.join(lock)).unwrap_or_default();
            let (krate, _) = why.split_once(':').unwrap_or_else(|| panic!("{lock} {id}: no crate"));
            let named = format!("name = \"{krate}\"\n");
            assert!(text.contains(&named), "{lock} {id}: {krate} is no longer in the lock");
        }
    }
}
