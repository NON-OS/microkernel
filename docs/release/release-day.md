# The steps of a release seal

This page is for the release signer: every step `nix run .#seal -- --release` needs, in the order
the seal runs them, what each one reads and what the release signer does for it. The dry run
judges the same steps on any checkout, with throwaway keys, and says which are missing before
release day.

## The dry run

```
tools/nonos-release-dry-run [--profile P] [--version V] [--tools DIR] [--keep-going]
```

It judges each step in order and stops at the first missing one with one sentence on what to do;
`--keep-going` judges every step and lists them all ([`tools/nonos_seal/dry_run.py`](../../tools/nonos_seal/dry_run.py "STEPS")).
It reads the profile from `nonos.toml` and the version from `VERSION` unless they are named, and
the host tools from `NONOS_HOST_TOOLS`, as `nix run .#seal` sets it. It makes a throwaway key for
every key the seal reads in a scratch directory outside the tree, points the key paths of the seal at
them ([`tools/nonos_seal/keys.py`](../../tools/nonos_seal/keys.py "SIGNING_KEY")), signs with them where a
host tool is at hand, and removes the directory. It builds no image, reads no key of the release
and writes nothing in the tree.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    tree["the checkout"] -->|"profile, version, trust set"| dry["nonos-release-dry-run"]
    tools["host tools"] -->|"capsule-sign, sign-kernel"| dry
    dry -->|"throwaway keys"| scratch["scratch directory"]
    scratch -->|"signatures checked"| dry
    dry -->|"ready, or one sentence"| signer["the release signer"]
    signer -->|"nix run .#seal -- --release"| seal["the seal"]
```

## The rehearsal

```
tools/nonos-release-rehearsal [--version V] [--profile P] [--no-image] [--pcr4 FAMILY:BOOT:HEX ...] [--keep]
```

Where the dry run judges each step, the rehearsal does them: in a clone of `HEAD` made outside the
checkout, with throwaway keys made there by the scripts CI makes its keys with, it commits the
version, publishes a throwaway trust anchor, writes the ceiling, runs preflight and the dry run,
then `nix run .#seal -- --release`, answering each stop as the release signer would, and checks
what the seal made as a user and the production lane check it
([`rehearsal.py`](../../tools/nonos_seal/rehearsal.py "HOST")). Each step prints its result, and the
run ends by removing the clone and failing if the checkout's `git status` changed. Without `--pcr4`
the floor approvals cover a stand-in PCR 4, and the run says so: that value comes only from booting
the loader on each family. What it found for 0.9.4 is in
[the rehearsal of the 0.9.4 seal](0.9.4/release-rehearsal.md).

## The steps

Each step names the seal code that runs it; the dry run checks what that code needs.

1. **A committed tree.** The seal refuses a tree that differs from `HEAD` outside
   `nonos-data/trust`, `nonos-data/market` and `nonos-data/models`
   ([`preflight.py`](../../tools/nonos_seal/preflight.py "preflight")). Commit or set aside the rest.
2. **The version named.** `VERSION` names the release, and its notes are under `docs/release/`.
   The release signer seals the commit that sets both. Every capsule build reads `VERSION`, so
   this commit comes before any enrollment, and every capsule is enrolled again after it.
3. **A release profile.** The profile uses a release loader, never `dev-qemu`
   ([`__main__.py`](../../tools/nonos_seal/__main__.py "development loader")): standard, hardened,
   airgapped, qemu, core or server.
4. **The image capability ceiling.** The ceiling in the trust set is the one the capsule catalogue
   regenerates byte for byte ([`ceiling.py`](../../tools/nonos_seal/ceiling.py "require")). The
   release signer writes the regenerated eight bytes into
   `nonos-data/trust/policy/image_capability_ceiling.bin` with
   `python3 scripts/check_image_ceiling.py --write`; `--regen` names them and every capability
   that differs, and writes nothing.
5. **No private key in the checkout.** Git tracks no seed, PEM or key file and would pick up none
   ([`keys.py`](../../tools/nonos_seal/keys.py "guard")).
6. **The configuration of every image.** `tools/nonos-preflight --profile P` passes. A capsule
   whose grant changed since the last seal is noted; the seal signs it again
   ([next-seal.md](next-seal.md)).
7. **The host tools.** `capsule-sign`, `nonos-stark-enroll`, `sign-kernel`, `embed-trailer`,
   `marketplace-index` and `nonos_toolchain`, as the flake builds them
   ([`preflight.py`](../../tools/nonos_seal/preflight.py "Tools")).
8. **The keys the seal reads.** On the signing machine, at the paths `keys.py` names: the kernel
   Ed25519 seed and ML-DSA-65 key pair, the Ed25519 and ML-DSA-65 seeds of the trust anchor, the
   enrollment key, the device policy P-256 key, the marketplace operator seed, the seed pair of each
   publisher, and for a production loader the Secure Boot db key and certificate. The seal reads a
   private key only by handing its path to the tool that signs with it. The kernel seed is read at
   the path the environment variable `SIGNING_KEY` names, and without it at the default of
   [`keys.py`](../../tools/nonos_seal/keys.py "SIGNING_KEY"), under the loader's `keys` directory.
9. **The trust anchor signs with both keys.** `capsule-sign` signs the certificate of each capsule with
   the Ed25519 and ML-DSA-65 seeds of the trust anchor ([`capsules.py`](../../tools/nonos_seal/capsules.py "sign")).
   The dry run makes a policy of a throwaway anchor, signs a certificate with it and verifies the
   certificate against the policy.
10. **A trust set for each capsule signed.** Each capsule the profile ships has the public keys of its
    publisher under `nonos-data/trust/keys`. The capsules in `scripts/baselines/unsealed.txt`
    get their first trust set from this seal; a capsule with no publisher keys yet gets them from
    `capsule-sign keygen --alg ed25519|mldsa65 --out .keys/<prefix>_publisher_<alg>`, its `.pub`
    moved to `nonos-data/trust/keys`, as `nonos-ci/scratch-trust-bootstrap.sh` does.
    Every enrolled program whose built bytes or capabilities its committed manifest no longer
    binds is signed anew only when named: the seal lists them all and stops, and the release
    signer reads that list and seals again with `NONOS_SEAL_RESIGN=<the digest it prints>`
    ([`stale.py`](../../tools/nonos_seal/stale.py "refuse_unacknowledged")); a list that
    changes changes the digest. `python3 -m tools.nonos_seal.stale --enrolled --capsules "$(nix
    build .#capsules --no-link --print-out-paths)" --sign <host-tools>/bin/capsule-sign` prints
    the same list before the seal.
11. **The boot aggregate root signed for release.** Every release profile builds its kernel with
    `nonos-boot-aggregate`. The seal writes the bytes to sign under `aggregate-root/` beside its
    work directory and stops until the two signatures are there; the release signer makes them with
    `nonos-stark-enroll aggregate-root sign` and the seeds of the trust anchor, and seals again. The
    seal then installs them in the kernel before it is enrolled and signed
    ([`signed_root.py`](../../tools/nonos_seal/signed_root.py "install"),
    [boot-aggregate.md](../security/boot-aggregate.md)). The dry run makes, signs and installs a
    root with a throwaway anchor on a stand-in kernel.
12. **The kernel signed with both keys.** `sign-kernel` signs the enrolled kernel with the kernel
    Ed25519 seed and ML-DSA-65 key under the rollback index of `nonos.toml`, and verifies what it
    wrote ([`chain.py`](../../tools/nonos_seal/chain.py "sign_kernel")).
13. **The boot-root record.** `boot_root.approval` names the bootloader root the seal enrolls;
    when it does not, the seal signs it again with the device policy key
    ([`chain.py`](../../tools/nonos_seal/chain.py "records")).
14. **Secure Boot for a production loader.** Hardened and airgapped images use the production
    loader, which the seal signs with the db key through `sbsign`, or `osslsigncode` on macOS
    ([`chain.py`](../../tools/nonos_seal/chain.py "secure_boot")).
15. **The rollback floor approval.** Release media carry a `floor.approval` that covers every
    platform family and boot path in `nonos-data/trust/policy/floor_paths.toml`
    ([`floor_gate.py`](../../tools/nonos_seal/floor_gate.py "require")). The release signer boots
    the release loader on each family, records the PCR 4 of each path and signs the approvals with
    `nonos-policy-approve floor`.
16. **The second build.** The seal builds the kernel and the loader again from the sealed tree and
    compares them byte for byte ([`verify.py`](../../tools/nonos_seal/verify.py "reproduced")), so
    nix runs on the signing machine.

## What the seal reads besides the keys

The market phase of a release seal takes the pinned content of every source recipe of the Linux
catalogue ([`ensure.py`](../../tools/nonos_linux_sources/ensure.py "ensure")): from the cache
`NONOS_LINUX_SOURCES_CACHE` (`~/.cache/nonos/linux-sources` by default), the content branch, or
upstream's release. For 0.9.4 the content branch is not published, the darkfi contents are made
only by the builds the [darkfi page](../using/darkfi.md#where-this-comes-from) lists, and a recipe
that resolves a Debian closure remakes its pinned content only while Kali's index gives the same
closure. The release signer brings those contents in the cache, from the machine that pinned them.

The toolchain bundles of the tools partition are the ones `nonos-data/toolchains/records.bin`
names, and the seal packs each from the tree given with `--toolchain NAME=TREE` and stops when
the records name a bundle not given or the packed bundles make other records
([`toolchains.py`](../../tools/nonos_seal/toolchains.py "give each with --toolchain")). While the
file is empty the image ships no bundle and the seal takes no `--toolchain`. A release that ships
the app images of `make full` commits their records first and seals with
`--toolchain linux=target/medium-linux`; for python3, cc, cargo and go,
which a release must start with no network, `tools/nonos-release-languages`
writes those records and prints the seal argument, as
[the toolchain records](../../nonos-data/toolchains/README.md#the-app-images-of-make-full) show.

## What the dry run does not judge

- It signs a stand-in file, not the kernel the flake builds; the kernel, the loader and the
  capsules are built only by the seal.
- It does not boot anything: step 15 needs each platform family booted.
- Steps 9 and 12 run only when the host tools are named; without them the run stops at step 7.

## Tests

`tools/nonos_dev_image_tests/test_release_dry_run.py` runs the dry run on a tree made in the test
with a shell that answers for the tools: a tree ready in every step passes, the run stops at the
first missing step and with `--keep-going` lists them in order, each step says what is missing,
and the throwaway keys go to the scratch directory, leaving the tree as it was. The mutants of
`verification/host_mutants/release-dry-run.json` remove each rule in turn, and the test fails for
each. `tools/nonos_dev_image_tests/test_release_rehearsal.py` runs the rehearsal with git real and
every other tool answered, and `verification/host_mutants/release-rehearsal.json` holds its mutants.
