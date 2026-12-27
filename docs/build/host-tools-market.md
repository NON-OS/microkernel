# Host tools: Market

Part of [Host tools](host-tools.md): the tools behind the market and the signed indexes it embeds.

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-market-index` | runs `nonos-market-catalogue`, then `nonos-market-sign-releases`, then the `marketplace-index` CLI to sign and verify the index the market capsule embeds; with no operator seed it writes an empty file (`seed`, `tools/nonos-market-index:51-73`) | the make build (`MARKET_INDEX_BIN`, [`mk/21-market.mk:17-27`](../../mk/21-market.mk#L17-L27 "MARKET_INDEX_BIN")) and phase 1 of the seal (`INDEX`, [`tools/nonos_seal/market.py:33-44`](../../tools/nonos_seal/market.py#L33-L44 "INDEX")) | `make seal` |
| `tools/nonos-market-catalogue`, with `tools/nonos_market_catalogue` | builds the index JSON from three sources: capsules the tree signed, Linux packages it fetched and hashed itself, and `community` submissions; it signs nothing (`tools/nonos-market-catalogue:17-36`) | `nonos-market-index` (`run`, `tools/nonos-market-index:68-69`) | `python3 tools/nonos-market-catalogue --out cat.json --no-nonos --operator-pubkey HEX --linux-list userland/capsule_market/linux-packages.txt --serial 1` |
| `tools/nonos-market-sign-releases` | signs, one CLI call each, every release whose `publisher_pubkey` is the and of the operator that has no signature yet, leaves third party releases alone, and exits 1 unless every release ends up signed (`tools/nonos-market-sign-releases:45-80`) | `nonos-market-index` (`run`, `tools/nonos-market-index:70-71`) | `python3 tools/nonos-market-sign-releases --cli CLI --index cat.json --key-file SEED --operator-pubkey HEX` |

Without the operator key, the seal signs no new market index or model catalogue, and the capsules embed the signed files committed under `nonos-data/market` and `nonos-data/models`, or nothing when none is committed (`signedInputs`, [`tools/nix/capsules.nix:79-87`](../../tools/nix/capsules.nix#L79-L87 "name")). The seal accepts that only for an image with the development loader or path-only [attestation](../overview/glossary-amnesic-boot.md#attestation), and refuses to seal any other (`required`, [`tools/nonos_seal/__main__.py:89-91`](../../tools/nonos_seal/__main__.py#L89-L91 "required")). [Marketplace](../using/marketplace.md) shows what a person sees.

## Keys and trust

These tools make, use or name signing keys, and none was run on this tree. [Signing and publisher keys](../userland/signing-and-publisher-keys.md) and [The seal](seal.md) describe the chain they serve.

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-seal`, with `tools/nonos_seal` | the seal, which turns the unsigned artifacts of the build into a signed image (`nonos_seal`, `tools/nonos-seal:18-19`) | `make seal` and `nix run .#seal` (`seal`, [`Makefile:131-132`](../../Makefile#L131-L132 "seal")) | `nix run .#seal` |
| `tools/nonos-enroll`, with `tools/nonos_enroll` | checks a capsule set from a reproducible builder, then signs and enrolls exactly those bytes, in five steps (`artifact`, [`tools/nonos_enroll/__main__.py:18-26`](../../tools/nonos_enroll/__main__.py#L18-L26 "artifact")) | by hand, on the artifact the `build-for-enrollment` workflow publishes when started by hand (`workflow_dispatch`, `.github/workflows/build-for-enrollment.yml:1-12`) | `python3 tools/nonos-enroll --from DIR` |
| `tools/nonos-capsule-key-prefixes` | prints the publisher key prefix, the `CAPSULE_BIN_NAME`, of every capsule the make files include (`tools/nonos-capsule-key-prefixes:17-19`) | the release signer, which makes one publisher pair per prefix | `python3 tools/nonos-capsule-key-prefixes` |
| `tools/nonos-policy-approve`, with `tools/nonos_policy` | computes a release kernel [PCR](../overview/glossary-linux-personality.md#pcr) 9 and writes the approval the TPM asks for before it releases the [device secret](../overview/glossary-claim-epoch.md#device-secret); `boot-root` writes the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record); it never creates a key (`approve`, `tools/nonos-policy-approve:17-31`) | the seal (`records`, [`tools/nonos_seal/chain.py:77-93`](../../tools/nonos_seal/chain.py#L77-L93 "records")) and the make build (`BOOTLOADER_ATTEST_ROOT_BIN`, [`mk/20-build.mk:1850-1864`](../../mk/20-build.mk#L1850-L1864 "BOOTLOADER_ATTEST_ROOT_BIN")) | `python3 tools/nonos-policy-approve show --transcript T --root R --pub P` |

## Coverage and evidence

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-receipt` | prints the receipt of the build, every artifact by sha256, the toolchain and every pinned input, against the receipt committed for the profile (`compare`, `tools/nonos-receipt:167-183`), and writes the new receipt over it. A build whose commit and inputs match but whose bytes differ is `NOT REPRODUCED`: its receipt goes beside the committed one, never over it, and the tool exits 1 (`main`, `tools/nonos-receipt:243-263`). It also fails when the kernel embeds a capsule whose feature the profile takes out, or lacks an installer capsule the profile asks for (`enforcement`, `tools/nonos-receipt:103-128`) | `make` after the build (`receipt`, [`Makefile:118-122`](../../Makefile#L118-L122 "receipt")) | `nix run .#receipt` |
| `tools/nonos-check-report` | builds every flake check in one `nix build`, prints passed or failed for each with the test count of each [proof crate](../overview/glossary-peer-list.md#proof-crate), the end of each failed log and the bill of materials, writes the same record as JSON, and exits non-zero when a check failed (`main`, `tools/nonos-check-report:58-119`); its help names `--keep-going-jobs`, but the option is `--jobs` (`--jobs`, `tools/nonos-check-report:60`) | `make check` (`check`, [`Makefile:127-128`](../../Makefile#L127-L128 "check")) | `nix run .#check-report -- --jobs 4` |
| `tools/nonos-proof-coverage` | counts the ring 0 lines a theorem over extracted code constrains; with `--baseline` it fails below the floor of 163 in `scripts/baselines/proof-coverage.txt` (`budget`, `tools/nonos-proof-coverage:17-42`) | `make nonos-mk-tcb` (`TCB_BUDGET`, [`mk/40-boot-verify.mk:32-34`](../../mk/40-boot-verify.mk#L32-L34 "TCB_BUDGET")) and `nonos-verify build` (`proof`, [`nonos-verify/src/build.rs:60-66`](../../nonos-verify/src/build.rs#L60-L66 "proof")) | `python3 tools/nonos-proof-coverage --by-file` |
| `tools/nonos-linux-coverage` | counts the Linux syscalls the personality serves against the x86_64 table, fails below the floor its [baseline](../overview/glossary-amnesic-boot.md#baseline) file holds, and with `--serial` weighs them by what guests called (`served`, `tools/nonos-linux-coverage:17-33`) | the `static-abi` flake check (`staticChecks`, [`tools/nix/checks.nix:297-318`](../../tools/nix/checks.nix#L297-L318 "staticChecks")) | `python3 tools/nonos-linux-coverage --list` |
| `tools/nonos-wayland-coverage` | counts the Wayland globals the `REGISTRY` of the shim advertises against the ones clients want, listed in `WANTED` (`tools/nonos-wayland-coverage:17-31`) | the `static-abi` flake check (`staticChecks`, [`tools/nix/checks.nix:297-318`](../../tools/nix/checks.nix#L297-L318 "staticChecks")) | `python3 tools/nonos-wayland-coverage --serial target/qemu/serial.log` |
| `tools/nonos-verify-matrix`, with `tools/nonos_matrix` | runs the `proof-crates`, `static-checks` or `crates` rows on a checkout, and writes one log per row and a summary naming the commit into an evidence folder named by `--label` (`ROWS`, [`tools/nonos_matrix/rows.py:55`](../../tools/nonos_matrix/rows.py#L55 "crates")) | by hand | `python3 tools/nonos-verify-matrix --label main proof-crates static-checks` |
| `tools/extraction` | `regen.py` regenerates every extraction crate listed in `verification/extraction/crates.json` and fails on any drift in the generated Lean (`run`, [`tools/extraction/regen.py:149-172`](../../tools/extraction/regen.py#L149-L172 "crates")); `sweep.py`, `mirror_crate.py` and `closure_crate.py` make new crates | `regen.py` in `.github/workflows/verify.yml`; the others by hand | `python3 tools/extraction/regen.py --repo-root .` |
| `tools/arm_kernel_report.py` | reads the built aarch64 kernel ELF itself, with no binutils, and reports what it holds (`KERNEL`, [`tools/arm_kernel_report.py:43-69`](../../tools/arm_kernel_report.py#L43-L69 "KERNEL")) | by hand | `python3 tools/arm_kernel_report.py --fast` |
| `tools/nonos_console.py` | prints counts read from the tree and the kernel ELF, section by section; its `attack` section tampers with copies of the built artifacts and fails when one is not refused ([`tools/nonos_console.py:1447-1459`](../../tools/nonos_console.py#L1447-L1459 "attack")) | by hand | `python3 tools/nonos_console.py tcb` |
| `tools/nonos_system_map.py` | prints the authority each capsule holds, read from its `Capsule.mk` and its signed artifacts (`TRUST`, [`tools/system_map_consts.py:23`](../../tools/system_map_consts.py#L23 "TRUST")) | by hand | `python3 tools/nonos_system_map.py --tsv` |

The proof coverage count and `nonos-tcb` read the dep-info of a kernel build. Run on this tree without one, both print `no kernel dep-info; build the kernel first` and exit 2.

Both coverage tools were run on 2026-12-20 with their baselines:

```
python3 tools/nonos-linux-coverage --baseline scripts/baselines/linux-syscalls.txt
python3 tools/nonos-wayland-coverage --baseline scripts/baselines/wayland-globals.txt
```

They printed `[syscalls] 256 of 373 served (68.6%)` and `117 refused on purpose, 0 unserved` against a floor of 256, and `[wayland] 16 of 24 wanted globals advertised` against a floor of 5, and both exited 0. Inside the flake they run in `static-abi` after `scripts/check_prebuilt.py`, which exited 0 on the same day (`scripts`, [`tools/nix/checks.nix:295-306`](../../tools/nix/checks.nix#L295-L306 "scripts")).

## Test vectors

Each generator writes vectors that are committed beside the code they test. They need the reference programs, and two of them make throwaway GnuPG keys; none was run on this tree.

| tool | what it writes | read by | example |
|---|---|---|---|
| `tools/nonos-deb-vectors` | a small Debian archive of three packages, compressed with xz, zstd and gzip, with a `Packages` index and a `Release` signed by a throwaway GnuPG key (`PKGS`, `tools/nonos-deb-vectors:17-42`) | the `capsule_linux_proofs` proof crate, from `userland/capsule_linux_proofs/vectors/deb` (`ARCHIVE`, [`userland/capsule_linux_proofs/src/tests/install/deb_chain_tests.rs:27`](../../userland/capsule_linux_proofs/src/tests/install/deb_chain_tests.rs#L27 "ARCHIVE")) | `python3 tools/nonos-deb-vectors userland/capsule_linux_proofs/vectors/deb` |
| `tools/nonos-openpgp-vectors` | public keys, detached signatures and fingerprints from throwaway GnuPG keys, so the verifier is checked against the output of GnuPG (`KEYS`, `tools/nonos-openpgp-vectors:17-38`) | the tests of `userland/openpgp`, from `userland/openpgp/tests/vectors` | `python3 tools/nonos-openpgp-vectors userland/openpgp/tests/vectors` |
| `tools/nonos-xz-vectors` | the inputs of the zstd generator compressed by the reference `xz`, one file per entry of `VECTORS` (`tools/nonos-xz-vectors:17-35`) | the tests of `userland/xz`, from `userland/xz/tests/vectors` | `python3 tools/nonos-xz-vectors userland/xz/tests/vectors` |
| `tools/nonos-zstd-vectors` | deterministic inputs compressed by the reference `zstd` (`VECTORS`, `tools/nonos-zstd-vectors:17-85`); the Rust tests rebuild the inputs with their own copy of the generator in `userland/zstd/tests/support`, so the decoder is never checked against its own output | the tests of `userland/zstd`, from `userland/zstd/tests/vectors` | `python3 tools/nonos-zstd-vectors userland/zstd/tests/vectors` |

The flake checks do not run the `openpgp`, `xz` or `zstd` tests: those crates are not proof crates (`proofDirs`, [`tools/nix/checks.nix:22-32`](../../tools/nix/checks.nix#L22-L32 "proofDirs")). The `capsule_linux_proofs` crate passed its 1308 tests on the host on 2026-12-21.

## Assets and pins

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-wallpaper-pack` | `pack` writes the wallpaper collection, the files `nonos-data/wallpapers/catalog.txt` names end to end; `pins` rewrites the offset, length and SHA-256 the wallpaper catalog holds each one to; `check` fails when those pins are stale (`PINS`, `tools/nonos-wallpaper-pack:4-26`) | the make build (`NONOS_WALLPAPER_COLLECTION`, [`mk/40-boot-disk.mk:181-185`](../../mk/40-boot-disk.mk#L181-L185 "NONOS_WALLPAPER_COLLECTION")), the seal (`store_entries`, [`tools/nonos_seal/store.py:85-86`](../../tools/nonos_seal/store.py#L85-L86 "wallpapers")), and the `wallpaper-pins` flake check (`driftChecks`, [`tools/nix/checks.nix:1-24`](../../tools/nix/checks.nix#L1-L24 "check")) | `python3 tools/nonos-wallpaper-pack check` |
| `tools/nonos-ui-measure` | prints the size of each UI screendump, its distinct colours (one colour is a dead display) and its accent share, the pixels at either NØNOS accent over all pixels, which the UI identity rules keeps under 2%; `--budget PCT` exits 1 over it (`tools/nonos-ui-measure:17-29`) | the report of every UI unit, and its `--self-test` in the `static-abi` flake check (`tools/nix/checks.nix`) | `python3 tools/nonos-ui-measure --self-test` |
| `tools/nonos-icon-store` | draws the Marketplace icon as an 8-bit coverage mask from strokes on a 20-unit grid, sampled to 192 square, to match `about.svg` (`tools/nonos-icon-store:17-28`) | by hand | `python3 tools/nonos-icon-store --out userland/assets/icons/store.a8` |
| `tools/nonos-etna-banners`, with `tools/etna_png.py` | scales the wallet section header art from an Etna-iOS checkout to a 560 pixel width by default, with `shrink`, and writes the index the wallet reads (`tools/nonos-etna-banners:17-42`) | by hand | `python3 tools/nonos-etna-banners ETNA OUT` |
| `tools/nonos-qwen-tier.py`, with `tools/nonos_qwen_tier` | puts a Qwen tier on a disk, with `list`, `fetch`, `plan`, `catalogue`, `mirror` and `show`; tiers and digests come from the pinned tables of the Linux personality ([`tools/nonos_qwen_tier/__init__.py:21-34`](../../tools/nonos_qwen_tier/__init__.py#L21-L34 "mirror")) | the seal, which lays the `qwen3-0.6b` tier on the stick (`STICK_TIER`, [`tools/nonos_seal/media.py:36`](../../tools/nonos_seal/media.py#L36 "STICK_TIER"), and [`tools/nonos_seal/media.py:36-45`](../../tools/nonos_seal/media.py#L36-L45 "STICK_TIER")), and the make build (`MODEL_CATALOGUE_BIN`, [`mk/22-models.mk:22-25`](../../mk/22-models.mk#L22-L25 "MODEL_CATALOGUE_BIN")) | `python3 tools/nonos-qwen-tier.py list` |
| `tools/nonos-data-plan.py`, with `tools/nonos_data_plan` | writes the [disk plan](../overview/glossary-claim-epoch.md#disk-plan) sector at `PLAN_LBA`, sector 245,760 ([`tools/nonos_data_plan/image.py:29`](../../tools/nonos_data_plan/image.py#L29 "PLAN_LBA")), and copies at most 30 files to import past the [data volume](../overview/glossary-claim-epoch.md#data-volume) (`MAX_IMPORTS`, [`tools/nonos_data_plan/__main__.py:26`](../../tools/nonos_data_plan/__main__.py#L26 "MAX_IMPORTS")) | the seal (`STICK_TIER`, [`tools/nonos_seal/media.py:36-47`](../../tools/nonos_seal/media.py#L36-L47 "STICK_TIER")) and `nonos-qwen-tier.py plan` | `python3 tools/nonos-data-plan.py IMAGE --volume-sectors N --import FILE` |
| `tools/nonos-nix-pin` | hashes the tree of each git commit a `Cargo.lock` names that has no hash yet, the way the flake will, into `tools/nix/git-sources.json`, and `--all` hashes them all again; `--check` only fails on a commit with no entry (`tools/nonos-nix-pin:18-32`) | the `git-pins` flake check (`driftChecks`, [`tools/nix/checks.nix:507-528`](../../tools/nix/checks.nix#L507-L528 "driftChecks")) | `python3 tools/nonos-nix-pin --check` |
| `tools/nonos-starks-sync` | writes the STARKs commit that `flake.lock` pins into every `Cargo.toml` that names it and every `Cargo.lock`; `--check` fails on any manifest or lock that disagrees, a dependency with no commit, a branch or a tag among them (`tools/nonos-starks-sync`, `tools/nonos_starks/manifest.py`) | the `starks-pin` flake check (`driftChecks`, [`tools/nix/checks.nix:485-511`](../../tools/nix/checks.nix#L485-L511 "driftChecks")) and `.github/workflows/starks-bump.yml` | `python3 tools/nonos-starks-sync --check` |
| `tools/nonos-unicode-width` | `gen.py` writes the shell character-width table, `userland/nonos_shell/src/edit/width_table.rs`, from the Unicode Character Database the running Python carries: zero cells for the nonspacing and enclosing marks, two for East Asian Wide and Fullwidth; `--check` fails when the committed table is not what that database gives (`main`, `tools/nonos-unicode-width/gen.py:105-113`) | the `unicode-width` flake check, on the Python 3.13 that `pythonUnicode` pins ([`tools/nix/checks.nix:550-556`](../../tools/nix/checks.nix#L550-L556 "pythonUnicode"), [`tools/nix/pins.nix:25`](../../tools/nix/pins.nix#L25 "pythonUnicode")) | `python3 -I tools/nonos-unicode-width/gen.py --check` |

These were run on 2026-12-20 and passed: `nonos-wallpaper-pack check` and `nonos-nix-pin --check` printed nothing and exited 0, `nonos-starks-sync --check` reported that every manifest follows STARKs main and every lock names, and `nonos-qwen-tier.py list` printed 20 tiers, the smallest `small` at 0.49 GB and the largest, `max` and `coder-32b`, at 19.85 GB. [Local model](../using/local-ai.md) says how a person picks a tier. `nonos-nix-pin` without `--check` and `nonos-starks-sync` without `--check` fetch over the network and rewrite pinned files.

## Apps and kernel configuration

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-app` | installs a crates.io program as a signed, attested tool capsule, with `add`, `regen`, `list` and `pack`; `add` also makes the publisher keys of the tool (`tools/nonos-app:6-16`). `add` and `regen` write from `userland/apps.list` the Cargo feature of each tool, `nonos-capsule-<slug>`, and the `nonos-tool-capsules` group, beside the kernel registry and the Launchpad table | by hand | `tools/nonos-app list` |
| `tools/nonos-config` | chooses the components of an image of your own and writes `.nonos-config`, by flags or by questions ([configure-by-script.md](configure-by-script.md)) | `make nonos-mk-menuconfig`; `make nonos-mk-from-config` builds from the file (`FROM_CONFIG_DEPS`, [`mk/20-build.mk:1463-1484`](../../mk/20-build.mk#L1463-L1484 "FROM_CONFIG_DEPS")) | `make nonos-mk-menuconfig` |

`tools/nonos-app list` was run on 2026-12-20 and printed the 9 tools in `userland/apps.list` with their service and reply ports, the first `grex` on 4900 and 4901 and the last `cpython` on 5212 and 5213. [Userland](../userland/README.md) describes the tool capsules.

## Parts

- [Benchmarks, security checks, and boot tests with no scripts](host-tools-market-checks.md)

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
