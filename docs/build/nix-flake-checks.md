# The Nix flake: checks

Every check the flake builds, how to run them one at a time or all together, and what stays outside the flake; part of [The Nix flake](nix-flake.md).

## Checks

`nix flake check` builds every check for the host. Each check is its own derivation, cached until its inputs change, so a failure names itself (`checks.nix`, [`tools/nix/checks.nix:1-3`](../../tools/nix/checks.nix#L1-L3 "check")). The set is the union of five groups (`proofChecks`, [`tools/nix/checks.nix:174`](../../tools/nix/checks.nix#L174 "proofChecks")):

| group | names | what each one does |
|---|---|---|
| proof crates | `proofs-<crate>` | `cargo test` of one [proof crate](../overview/glossary-peer-list.md#proof-crate) with overflow checks on and one test thread, then clippy with warnings as errors (`script`, [`tools/nix/checks.nix:143-153`](../../tools/nix/checks.nix#L143-L153 "script")) |
| cargo checks | `nonos-verify`, `attest-poc`, `attest-battery`, `qjs-prelude`, and six `kernel-features-<set>` | the lint and hygiene scan of the verification engine, the attestation tests and attacks, the browser prelude tests, and a kernel `cargo check` per optional feature set (`cargoChecks`, [`tools/nix/checks.nix:169-217`](../../tools/nix/checks.nix#L169-L217 "cargoChecks")) |
| profile checks | `kernel-profile-<profile>` | a kernel `cargo check` with exactly the features each profile resolves to (`profileChecks`, [`tools/nix/checks.nix:257-276`](../../tools/nix/checks.nix#L257-L276 "profileChecks")) |
| static checks | `static-hygiene`, `static-abi`, `static-tree`, `static-evidence` | the Python and shell checks over the whole tree (`staticChecks`, [`tools/nix/checks.nix:271-307`](../../tools/nix/checks.nix#L271-L307 "staticChecks")) |
| drift checks | `catalogues`, `inputs`, `git-pins`, `wallpaper-pins`, `starks-pin`, `shield-vectors-pin`, `busybox-source`, `rust-src-lock`, `config` | the inputs of the flake itself held to the tree they mirror (`driftChecks`, [`tools/nix/checks.nix:456-507`](../../tools/nix/checks.nix#L456-L507 "driftChecks")) |

The proof crates are every `userland/*_proofs` directory with a `Cargo.lock`, 268 on 2026-12-20, and the 138 test lanes of `tools/nix/test-lanes.json`, which `scripts/check_test_lanes.py` writes from the manifests (`proofDirs`, [`tools/nix/checks.nix:20-24`](../../tools/nix/checks.nix#L20-L24 "proofDirs")). The two live [TPM](../overview/glossary-stark-proof.md#tpm) suites run on Linux only and fail when a live test was skipped (`needsTpm`, [`tools/nix/checks.nix:28-30`](../../tools/nix/checks.nix#L28-L30 "needsTpm")). A few crates are not yet clippy clean in their tests, or at all, and are listed by name; the comment beside the lists says they only shrink (`lintLib`, [`tools/nix/checks.nix:97-107`](../../tools/nix/checks.nix#L97-L107 "lintLib")).

Count the checks for a host:

```
nix eval --json .#checks.x86_64-linux --apply builtins.attrNames
```

On 2026-12-20 that gives 457 checks on x86_64-linux, 443 on aarch64-linux and 440 on aarch64-darwin. On x86_64-linux the 457 are 269 checks named after a proof crate, 137 `proofs-` checks for other test crates and for proof crates built with a feature, 14 kernel profiles, 8 kernel feature sets, 5 static checks and 24 others, the 9 drift checks among them. [ci.md](ci.md) says how they stood in the run of 6 October 2026.

### Run them

```
make check
```

Not tested in this release.

`make check` runs `nix run .#check-report` (`check`, [`Makefile:127-128`](../../Makefile#L127-L128 "check")). It builds every check for this host in one `nix build --keep-going`, then prints `PASS` or `FAIL` for each, the number of tests each proof crate ran, and the size of the bill of materials, writes the same record as a JSON file in the checkout, and exits non-zero when any check failed (`main`, `tools/nonos-check-report:58-69`). It asks Nix for the derivation of every check in one evaluation, so a single check that does not evaluate stops the whole report. CI runs `nix flake check -L --keep-going` instead, on Linux and on macOS, one `matrix` entry each (`.github/workflows/verify.yml:39-60`).

One check by name, with its log streamed:

```
nix build .#checks.x86_64-linux.proofs-prove_proofs -L
```

Not tested in this release.

### What stays outside the flake

Kani, Verus, the Charon and Aeneas extraction, `cargo-fuzz` runs and the `cargo-audit` advisory feed need a network or a toolchain no lock pins yet, so they keep their own workflows (`checks.nix`, [`tools/nix/checks.nix:1-8`](../../tools/nix/checks.nix#L1-L8 "check")). [ci.md](ci.md) lists them.
