# Host tools: Market

The second part of [Host tools](host-tools.md).

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-market-index` | runs `nonos-market-catalogue`, then `nonos-market-sign-releases`, then the `marketplace-index` CLI to sign and verify the index the market capsule embeds; with no operator seed it writes an empty file (`seed`, `tools/nonos-market-index:51-73`) | the make build (`MARKET_INDEX_BIN`, [`mk/21-market.mk:17-27`](../../mk/21-market.mk#L17-L27 "MARKET_INDEX_BIN")) and phase 1 of the seal (`INDEX`, [`tools/nonos_seal/market.py:33-44`](../../tools/nonos_seal/market.py#L33-L44 "INDEX")) | `make seal` |
| `tools/nonos-market-catalogue`, with `tools/nonos_market_catalogue` | builds the index JSON from three sources: capsules the tree signed, Linux packages it fetched and hashed itself, and `community` submissions; it signs nothing (`tools/nonos-market-catalogue:17-36`) | `nonos-market-index` (`run`, `tools/nonos-market-index:68-69`) | `python3 tools/nonos-market-catalogue --out cat.json --no-nonos --operator-pubkey HEX --linux-list userland/capsule_market/linux-packages.txt --serial 1` |
| `tools/nonos-market-sign-releases` | signs, one CLI call each, every release whose `publisher_pubkey` is the and of the operator that has no signature yet, leaves third party releases alone, and exits 1 unless every release ends up signed (`tools/nonos-market-sign-releases:45-80`) | `nonos-market-index` (`run`, `tools/nonos-market-index:70-71`) | `python3 tools/nonos-market-sign-releases --cli CLI --index cat.json --key-file SEED --operator-pubkey HEX` |

Without the operator key, the seal signs no new market index or model catalogue, and the capsules embed the signed files committed under `nonos-data/market` and `nonos-data/models`, or nothing when none is committed (`signedInputs`, [`tools/nix/capsules.nix:79-87`](../../tools/nix/capsules.nix#L79-L87 "name")). The seal accepts that only for an image with the development loader or path-only [attestation](../overview/glossary-amnesic-boot.md#attestation), and refuses to seal any other (`required`, [`tools/nonos_seal/__main__.py:64-66`](../../tools/nonos_seal/__main__.py#L64-L66 "required")). [Marketplace](../using/marketplace.md) shows what a person sees.

## Keys and trust

These tools make, use or name signing keys, and none was run on this tree. [Signing and publisher keys](../userland/signing-and-publisher-keys.md) and [The seal](seal.md) describe the chain they serve.

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-seal`, with `tools/nonos_seal` | the seal, which turns the unsigned artifacts of the build into a signed image (`nonos_seal`, `tools/nonos-seal:18-19`) | `make seal` and `nix run .#seal` (`seal`, `Makefile:63-64`) | `nix run .#seal` |
| `tools/nonos-enroll`, with `tools/nonos_enroll` | checks a capsule set from a reproducible builder, then signs and enrolls exactly those bytes, in five steps (`artifact`, [`tools/nonos_enroll/__main__.py:18-26`](../../tools/nonos_enroll/__main__.py#L18-L26 "artifact")) | by hand, on the artifact the `build-for-enrollment` workflow publishes when started by hand (`workflow_dispatch`, `.github/workflows/build-for-enrollment.yml:1-12`) | `python3 tools/nonos-enroll --from DIR` |
| `tools/nonos-capsule-key-prefixes` | prints the publisher key prefix, the `CAPSULE_BIN_NAME`, of every capsule the make files include (`tools/nonos-capsule-key-prefixes:17-19`) | the release signer, which makes one publisher pair per prefix | `python3 tools/nonos-capsule-key-prefixes` |
| `tools/nonos-policy-approve`, with `tools/nonos_policy` | computes a release kernel [PCR](../overview/glossary-linux-personality.md#pcr) 9 and writes the approval the TPM asks for before it releases the [device secret](../overview/glossary-claim-epoch.md#device-secret); `boot-root` writes the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record); it never creates a key (`approve`, `tools/nonos-policy-approve:17-31`) | the seal (`records`, [`tools/nonos_seal/chain.py:77-93`](../../tools/nonos_seal/chain.py#L77-L93 "records")) and the make build (`BOOTLOADER_ATTEST_ROOT_BIN`, `mk/20-build.mk:1329-1333`) | `python3 tools/nonos-policy-approve show --transcript T --root R --pub P` |

## Coverage and evidence

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-receipt` | prints the receipt of the build, every artifact by sha256, the toolchain and every pinned input, against the receipt committed for the profile (`compare`, `tools/nonos-receipt:167-183`), and writes the new receipt over it. A build whose commit and inputs match but whose bytes differ is `NOT REPRODUCED`: its receipt goes beside the committed one, never over it, and the tool exits 1 (`main`, `tools/nonos-receipt:243-263`). It also fails when the kernel embeds a capsule whose feature the profile takes out, or lacks an installer capsule the profile asks for (`enforcement`, `tools/nonos-receipt:103-128`) | `make` after the build (`receipt`, `Makefile:53-56`) | `nix run .#receipt` |
| `tools/nonos-check-report` | builds every flake check in one `nix build`, prints passed or failed for each with the test count of each [proof crate](../overview/glossary-peer-list.md#proof-crate), the end of each failed log and the bill of materials, writes the same record as JSON, and exits non-zero when a check failed (`main`, `tools/nonos-check-report:58-119`); its help names `--keep-going-jobs`, but the option is `--jobs` (`--jobs`, `tools/nonos-check-report:60`) | `make check` (`check`, `Makefile:58-61`) | `nix run .#check-report -- --jobs 4` |
| `tools/nonos-proof-coverage` | counts the ring 0 lines a theorem over extracted code constrains; with `--baseline` it fails below the floor of 163 in `scripts/baselines/proof-coverage.txt` (`budget`, `tools/nonos-proof-coverage:17-42`) | `make nonos-mk-tcb` (`TCB_BUDGET`, `mk/40-run.mk:359-364`) and `nonos-verify build` (`proof`, [`nonos-verify/src/build.rs:60-66`](../../nonos-verify/src/build.rs#L60-L66 "proof")) | `python3 tools/nonos-proof-coverage --by-file` |
| `tools/nonos-linux-coverage` | counts the Linux syscalls the personality serves against the x86_64 table, fails below the floor its [baseline](../overview/glossary-amnesic-boot.md#baseline) file holds, and with `--serial` weighs them by what guests called (`served`, `tools/nonos-linux-coverage:17-33`) | the `static-abi` flake check (`staticChecks`, [`tools/nix/checks.nix:271-292`](../../tools/nix/checks.nix#L271-L292 "staticChecks")) | `python3 tools/nonos-linux-coverage --list` |
| `tools/nonos-wayland-coverage` | counts the Wayland globals the `REGISTRY` of the shim advertises against the ones clients want, listed in `WANTED` (`tools/nonos-wayland-coverage:17-31`) | the `static-abi` flake check (`staticChecks`, [`tools/nix/checks.nix:271-292`](../../tools/nix/checks.nix#L271-L292 "staticChecks")) | `python3 tools/nonos-wayland-coverage --serial target/qemu/serial.log` |
| `tools/nonos-verify-matrix`, with `tools/nonos_matrix` | runs the `proof-crates`, `static-checks` or `crates` rows on a checkout, and writes one log per row and a summary naming the commit into an evidence folder named by `--label` (`ROWS`, [`tools/nonos_matrix/rows.py:55`](../../tools/nonos_matrix/rows.py#L55 "crates")) | by hand | `python3 tools/nonos-verify-matrix --label main proof-crates static-checks` |
| `tools/extraction` | `regen.py` regenerates every extraction crate listed in `verification/extraction/crates.json` and fails on any drift in the generated Lean (`run`, [`tools/extraction/regen.py:149-172`](../../tools/extraction/regen.py#L149-L172 "crates")); `sweep.py`, `mirror_crate.py` and `closure_crate.py` make new crates | `regen.py` in `.github/workflows/verify.yml`; the others by hand | `python3 tools/extraction/regen.py --repo-root .` |
| `tools/arm_kernel_report.py` | reads the built aarch64 kernel ELF itself, with no binutils, and reports what it holds (`KERNEL`, [`tools/arm_kernel_report.py:43-69`](../../tools/arm_kernel_report.py#L43-L69 "KERNEL")) | by hand | `python3 tools/arm_kernel_report.py --fast` |
| `tools/nonos_console.py` | prints counts read from the tree and the kernel ELF, section by section; its `attack` section tampers with copies of the built artifacts and fails when one is not refused ([`tools/nonos_console.py:1447-1459`](../../tools/nonos_console.py#L1447-L1459 "attack")) | by hand | `python3 tools/nonos_console.py tcb` |
| `tools/nonos_system_map.py` | prints the authority each capsule holds, read from its `Capsule.mk` and its signed artifacts (`TRUST`, [`tools/system_map_consts.py:23`](../../tools/system_map_consts.py#L23 "TRUST")) | by hand | `python3 tools/nonos_system_map.py --tsv` |

The proof coverage count and `nonos-tcb` read the dep-info of a kernel build. Run on this tree without one, both print `no kernel dep-info; build the kernel first` and exit 2.

Both coverage tools were run on this tree with their baselines:

```
python3 tools/nonos-linux-coverage --baseline scripts/baselines/linux-syscalls.txt
python3 tools/nonos-wayland-coverage --baseline scripts/baselines/wayland-globals.txt
```

They printed `[syscalls] 220 of 373 served (59.0%)` against a floor of 107, and `[wayland] 5 of 24 wanted globals advertised` against a floor of 5, and both exited 0. Run with `--list`, the first also names the 153 unserved calls by number, from `29 shmget` on. Inside the flake they run in `static-abi`, which failed at this commit at `scripts/check_prebuilt.py`, a step that runs before them (`scripts`, [`tools/nix/checks.nix:269-280`](../../tools/nix/checks.nix#L269-L280 "scripts")).

## Test vectors

Each generator writes vectors that are committed beside the code they test. They need the reference programs, and two of them make throwaway GnuPG keys; none was run on this tree.

| tool | what it writes | read by | example |
|---|---|---|---|
| `tools/nonos-deb-vectors` | a small Debian archive of three packages, compressed with xz, zstd and gzip, with a `Packages` index and a `Release` signed by a throwaway GnuPG key (`PKGS`, `tools/nonos-deb-vectors:17-42`) | the `capsule_linux_proofs` proof crate, from `userland/capsule_linux_proofs/vectors/deb` (`ARCHIVE`, [`userland/capsule_linux_proofs/src/tests/install/deb_chain_tests.rs:27`](../../userland/capsule_linux_proofs/src/tests/install/deb_chain_tests.rs#L27 "ARCHIVE")) | `python3 tools/nonos-deb-vectors userland/capsule_linux_proofs/vectors/deb` |
| `tools/nonos-openpgp-vectors` | public keys, detached signatures and fingerprints from throwaway GnuPG keys, so the verifier is checked against the output of GnuPG (`KEYS`, `tools/nonos-openpgp-vectors:17-38`) | the tests of `userland/openpgp`, from `userland/openpgp/tests/vectors` | `python3 tools/nonos-openpgp-vectors userland/openpgp/tests/vectors` |
| `tools/nonos-xz-vectors` | the inputs of the zstd generator compressed by the reference `xz`, one file per entry of `VECTORS` (`tools/nonos-xz-vectors:17-35`) | the tests of `userland/xz`, from `userland/xz/tests/vectors` | `python3 tools/nonos-xz-vectors userland/xz/tests/vectors` |
| `tools/nonos-zstd-vectors` | deterministic inputs compressed by the reference `zstd` (`VECTORS`, `tools/nonos-zstd-vectors:17-85`); the Rust tests rebuild the inputs with their own copy of the generator in `userland/zstd/tests/support`, so the decoder is never checked against its own output | the tests of `userland/zstd`, from `userland/zstd/tests/vectors` | `python3 tools/nonos-zstd-vectors userland/zstd/tests/vectors` |

The flake checks do not run the `openpgp`, `xz` or `zstd` tests: those crates are not proof crates (`proofDirs`, [`tools/nix/checks.nix:22-32`](../../tools/nix/checks.nix#L22-L32 "proofDirs")). The `capsule_linux_proofs` check passed its 369 tests at this commit.

## Assets and pins

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-wallpaper-pack` | `pack` writes the wallpaper collection, the files `nonos-data/wallpapers/catalog.txt` names end to end; `pins` rewrites the offset, length and SHA-256 the wallpaper catalog holds each one to; `check` fails when those pins are stale (`PINS`, `tools/nonos-wallpaper-pack:4-26`) | the make build (`NONOS_WALLPAPER_COLLECTION`, `mk/40-run.mk:75-78`), the seal (`store_entries`, [`tools/nonos_seal/store.py:58-59`](../../tools/nonos_seal/store.py#L58-L59 "wallpapers")), and the `wallpaper-pins` flake check (`driftChecks`, [`tools/nix/checks.nix:1-24`](../../tools/nix/checks.nix#L1-L24 "check")) | `python3 tools/nonos-wallpaper-pack check` |
| `tools/nonos-ui-measure` | prints the size of each UI screendump, its distinct colours (one colour is a dead display) and its accent share, the pixels at either NØNOS accent over all pixels, which the UI identity rules keeps under 2%; `--budget PCT` exits 1 over it (`tools/nonos-ui-measure:17-29`) | the report of every UI unit, and its `--self-test` in the `static-abi` flake check (`tools/nix/checks.nix`) | `python3 tools/nonos-ui-measure --self-test` |
| `tools/nonos-icon-store` | draws the Marketplace icon as an 8-bit coverage mask from strokes on a 20-unit grid, sampled to 192 square, to match `about.svg` (`tools/nonos-icon-store:17-28`) | by hand | `python3 tools/nonos-icon-store --out userland/assets/icons/store.a8` |
| `tools/nonos-etna-banners`, with `tools/etna_png.py` | scales the wallet section header art from an Etna-iOS checkout to a 560 pixel width by default, with `shrink`, and writes the index the wallet reads (`tools/nonos-etna-banners:17-42`) | by hand | `python3 tools/nonos-etna-banners ETNA OUT` |
| `tools/nonos-qwen-tier.py`, with `tools/nonos_qwen_tier` | puts a Qwen tier on a disk, with `list`, `fetch`, `plan`, `catalogue`, `mirror` and `show`; tiers and digests come from the pinned tables of the Linux personality ([`tools/nonos_qwen_tier/__init__.py:21-34`](../../tools/nonos_qwen_tier/__init__.py#L21-L34 "mirror")) | the seal, which lays the `qwen3-0.6b` tier on the stick (`STICK_TIER`, [`tools/nonos_seal/media.py:36`](../../tools/nonos_seal/media.py#L36 "STICK_TIER"), and [`tools/nonos_seal/media.py:36-45`](../../tools/nonos_seal/media.py#L36-L45 "STICK_TIER")), and the make build (`MODEL_CATALOGUE_BIN`, [`mk/22-models.mk:22-25`](../../mk/22-models.mk#L22-L25 "MODEL_CATALOGUE_BIN")) | `python3 tools/nonos-qwen-tier.py list` |
| `tools/nonos-data-plan.py`, with `tools/nonos_data_plan` | writes the [disk plan](../overview/glossary-claim-epoch.md#disk-plan) sector at `PLAN_LBA`, sector 245,760 ([`tools/nonos_data_plan/image.py:29`](../../tools/nonos_data_plan/image.py#L29 "PLAN_LBA")), and copies at most 30 files to import past the [data volume](../overview/glossary-claim-epoch.md#data-volume) (`MAX_IMPORTS`, [`tools/nonos_data_plan/__main__.py:26`](../../tools/nonos_data_plan/__main__.py#L26 "MAX_IMPORTS")) | the seal (`STICK_TIER`, [`tools/nonos_seal/media.py:36-47`](../../tools/nonos_seal/media.py#L36-L47 "STICK_TIER")) and `nonos-qwen-tier.py plan` | `python3 tools/nonos-data-plan.py IMAGE --volume-sectors N --import FILE` |
| `tools/nonos-nix-pin` | hashes the tree of each git commit a `Cargo.lock` names that has no hash yet, the way the flake will, into `tools/nix/git-sources.json`, and `--all` hashes them all again; `--check` only fails on a commit with no entry (`tools/nonos-nix-pin:18-32`) | the `git-pins` flake check (`driftChecks`, [`tools/nix/checks.nix:383-404`](../../tools/nix/checks.nix#L383-L404 "driftChecks")) | `python3 tools/nonos-nix-pin --check` |
| `tools/nonos-starks-sync` | writes the STARKs commit that `flake.lock` pins into every `Cargo.lock`; `--check` fails on any manifest or lock that disagrees (`tools/nonos-starks-sync:18-32`) | the `starks-pin` flake check (`driftChecks`, [`tools/nix/checks.nix:383-409`](../../tools/nix/checks.nix#L383-L409 "driftChecks")) and `.github/workflows/starks-bump.yml` | `python3 tools/nonos-starks-sync --check` |
| `tools/nonos-unicode-width` | `gen.py` writes the shell character-width table, `userland/nonos_shell/src/edit/width_table.rs`, from the Unicode Character Database the running Python carries: zero cells for the nonspacing and enclosing marks, two for East Asian Wide and Fullwidth; `--check` fails when the committed table is not what that database gives (`main`, `tools/nonos-unicode-width/gen.py:105-113`) | the `unicode-width` flake check, on the Python 3.13 that `pythonUnicode` pins ([`tools/nix/checks.nix:441-447`](../../tools/nix/checks.nix#L441-L447 "pythonUnicode"), [`tools/nix/pins.nix:25`](../../tools/nix/pins.nix#L25 "pythonUnicode")) | `python3 -I tools/nonos-unicode-width/gen.py --check` |

These were run on this tree and passed: `nonos-wallpaper-pack check` and `nonos-nix-pin --check` printed nothing and exited 0, `nonos-starks-sync --check` reported that every manifest follows STARKs main and every lock names, and `nonos-qwen-tier.py list` printed 17 tiers, the smallest `small` at 0.49 GB and the largest, `max` and `coder-32b`, at 19.85 GB. [Local model](../using/local-ai.md) says how a person picks a tier. `nonos-nix-pin` without `--check` and `nonos-starks-sync` without `--check` fetch over the network and rewrite pinned files.

## Apps and kernel configuration

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-app` | installs a crates.io program as a signed, attested tool capsule, with `add`, `regen`, `list` and `pack`; `add` also makes the publisher keys of the tool (`tools/nonos-app:6-15`) | by hand | `tools/nonos-app list` |
| `tools/nonos-config` | asks which capsule and driver features to build on the base `BASE_FEATURES` names, and writes `.nonos-config`; `--seed`, `--add`, `--remove` and `--components` run it without prompts (`tools/nonos-config:18-40`) | `make nonos-mk-menuconfig`; `make nonos-mk-from-config` builds from the file (`FROM_CONFIG_DEPS`, `mk/20-build.mk:970-979`) | `make nonos-mk-menuconfig` |

`tools/nonos-app list` was run on this tree and printed the 7 tools in `userland/apps.list` with their service and reply ports, from `grex` on 4900 and 4901 to `csview` on 4914 and 4915. [Userland](../userland/README.md) describes the tool capsules.

## Benchmarks

The benchmark code lives outside `tools/`, in the `nonos_bench_core` crate under `nonos-bench`, which the kernel and the Terminal `bench` command share (`nonos_bench_core`, [`nonos-bench/Cargo.toml:10-17`](../../nonos-bench/Cargo.toml#L10-L17 "nonos_bench_core")). It reports a run as percentiles and a maximum in cycles, never a mean, with the cost of the counter itself subtracted (`Summary`, [`nonos-bench/src/summary.rs:30-52`](../../nonos-bench/src/summary.rs#L30-L52 "Summary")). Its proof crate, `userland/bench_core_proofs`, passed its 12 tests at this commit.

| what | what it does | run by |
|---|---|---|
| the kernel feature `nonos-bench-micro` | compiles the in-kernel `suite` (`suite`, [`src/sys/bench/mod.rs:22-23`](../../src/sys/bench/mod.rs#L22-L23 "suite")), which runs once at boot; at this commit it times five hashes over a 4096-byte block, 64 times each, BLAKE3, SHA-256, SHA-512, SHA3-256 and Keccak-256 (`run`, [`src/sys/bench/suite/hashes.rs:26-72`](../../src/sys/bench/suite/hashes.rs#L26-L72 "report")), and prints each as a `[BENCH]` line on the serial console (`report`, [`src/sys/bench/measure/report.rs:27-31`](../../src/sys/bench/measure/report.rs#L27-L31 "report")) | `make nonos-mk-bench-micro` (`nonos_kernel_build`, `mk/20-build.mk:918-919`) and `make nonos-mk-arm-bench` |
| `make nonos-mk-bench` | runs `nonos-ci/bench_suite.py`, which times the build and a QEMU boot and writes the results to `NONOS_BENCH_OUT` (`NONOS_BENCH_OUT`, [`mk/50-ci.mk:46-54`](../../mk/50-ci.mk#L46-L54 "NONOS_BENCH_OUT")) | `.github/workflows/ci-benchmark.yml` (`NONOS_BENCH_OUT`, `.github/workflows/ci-benchmark.yml:104-123`), which `ci.yml` and the manual `benchmark.yml` call |

No benchmark was run on this tree, and the tree holds no benchmark run: `benchmarks/runs` carries only its README.

## Security checks

These tools check a claim the design makes. Each gets one line here; [Checking the security claims yourself](../security/checking-the-claims.md) gives the command for each, what a pass and a failure print, and whether CI runs it, and [Tests and proofs](../contributing/tests-and-proofs.md) explains the checks they belong to.

| tool | what it checks | run by |
|---|---|---|
| `tools/nonos-tcb` | counts the non-comment Rust lines under `src/` in the files the kernel build read, through `kernel_files`, and fails above the budget of 132,664 lines in `nonos-ci/baselines/tcb-x86_64-capsules.txt` (`tools/nonos-tcb:17-38`) | `make nonos-mk-tcb` (`TCB_BUDGET`, `mk/40-run.mk:359-363`) and `nonos-verify build` (`tcb`, `nonos-verify/src/build.rs:44-55`) |
| `tools/nonos-cap-audit` | fails on a [capability](../overview/glossary-boot-root-record.md#capability) nothing consults and on a syscall that is routed but not gated or not named; run on this tree it exits 1, because it now finds `IO` consulted while `IO` is still on its `UNENFORCED` list (`tools/nonos-cap-audit:121-134`) | by hand |
| `tools/nonos-assumptions` | fails when the security rests on something `verification/ASSUMPTIONS.md` does not name, or when a row of a found kind matches nothing; on this tree it printed `120 found, 10 stated, 0 unlisted, 0 stale` (`unlisted`, `tools/nonos-assumptions:55-63`) | the `static-abi` flake check and `make nonos-mk-check-assumptions` |
| `tools/nonos-mutant` | `--check` confirms every substitution in `verification/mutants.json` still applies exactly once; `--apply NAME` rewrites a worktree to that one mutant for a build and a boot, and `--verdict NAME LOG` says whether the log of the boot shows the line its hostile guest prints (`MUTANTS`, `tools/nonos-mutant:17-31`); on this tree `--check` printed `7 of 7 apply` | the `static-abi` flake check |
| `tools/nonos-amnesic-check` | with `--record`, writes the rows of an image `NONOSTR1` store table before a boot; with `--against`, names every row the boot added or changed and exits 1, which an [amnesic boot](../overview/glossary-amnesic-boot.md#amnesic-boot) must never cause (`main`, `tools/nonos-amnesic-check:51-71`). It reads only that table, nothing else on the disk, and stops on a store of more than 64 entries (`MAX`, `tools/nonos-amnesic-check:29-40`), while `tools/nix/store.json` lists 195 entries in its `linux` group alone | by hand |
| `tools/nonos-pcap-egress` | judges every frame a guest sent, from the egress capture, with no address exempt and against the committed allow-list, and reads the ingress capture only for relays (`tools/nonos_egress/`, rules in `judge.py`); a damaged capture is unreadable, an empty one EMPTY, one with no DHCP or no pinned peer INCOMPLETE; `--self-test` checks each rule and evasion, `mutants.py` the mutant of each rule | by `scripts/no_telemetry_qemu_capture.sh`, on the two captures `tools/nonos-qemu --capture` writes; the flake runs `--self-test` and `mutants.py` |
| `tools/nonos-efi-vars` | which UEFI variables a boot added, changed or removed between two edk2 variable stores, and whether each is one of the exact (vendor GUID, name) pairs the firmware writes on its own; a store of another format, or an after-store with no variable, is unreadable (`FIRMWARE`, `tools/nonos-efi-vars`); `--self-test` checks each rule | by `scripts/amnesic_boot_check.sh`, after each of its two boots; the flake runs `--self-test` |
| `tools/nonos-flip-byte` | copies a file with one byte flipped and its length kept, for a negative test (`main`, `tools/nonos-flip-byte:17-29`) | the tampered Linux guests (`LINUX_GUEST_TAMPERED`, [`userland/linux_guests/GuestFiles.mk:25-27`](../../userland/linux_guests/GuestFiles.mk#L25-L27 "LINUX_GUEST_TAMPERED")) |
| `tools/nonos-unit-check` | before a unit is pushed: every `.rs` file it adds or changes since its merge base with `main` (or `--base REF`) is rustfmt-clean with the `rustfmt.toml` of the repository, at most 75 lines or no longer than it was, and adds no `#[allow]`; the lines of the unit carry no private key material (`tools/nonos-unit-check:18-36`). It exits 1 on any finding. `--reached` lists the userland crates whose tests the unit must run, nested ones (a `libc_shim`, a `layout_tests` or `image_tests` lane, a fuzz crate) included: those holding a changed file; those whose targets or build script compile one, walked as rustc walks modules by the walker of the lane check itself (`scripts/test_lanes/modules.py`); those reading one by `include_str!` or `include_bytes!`, naming its path whole in a string of three parts or more, or building it by `concat!` around one argument, as the pin macros do; and their path dependents. Vendored and upstream crates count for changed files and dependencies only | every unit, by hand, before its push; the maintainers' gate runs the same rules; the flake runs `--self-test` in `static-abi`, and `nonos-ci/run-static-checks.sh` runs it too |
| `tools/ratchets` | modules the counting tools share, such as `budget`, which lets a number move one way only (`held`, `tools/ratchets/budget.py:16-21`), and three checks of their own: `disclosure.py` in `static-abi`, `proven_functions.py` in `static-evidence`, `stated_axioms.py` in `.github/workflows/verify.yml` | the flake checks and `verify.yml` |

## Boot tests with no scripts

Seventeen `nonos-mk-boot-*` targets, from `nonos-mk-boot-ramfs` to `nonos-mk-boot-terminal`, and `nonos-mk-pack-install-test` run shell scripts under `tests/boot`, such as `ramfs_round_trip` and `terminal_round_trip` ([`mk/40-run.mk:368-431`](../../mk/40-run.mk#L368-L431 "ramfs_round_trip")). This tree has no `tests/` folder, so none of these targets can run at this commit. The other boot targets, `nonos-mk-boot-matrix` and `nonos-mk-boot-evidence` among them, do not use `tests/boot`.

## See also

- [Build NONOS](README.md)
- [Make targets](make-targets.md)
- [The Nix flake](nix-flake.md)
- [The seal](seal.md)
- [CI](ci.md)
- [Reproducible builds](reproducible-builds.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Checking the security claims yourself](../security/checking-the-claims.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [The Linux personality](../userland/linux-personality.md)
- [Storage drivers](../drivers/storage/README.md)
