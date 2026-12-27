# The rehearsal of the 0.9.4 seal

What `tools/nonos-release-rehearsal` found when it did, on main, everything
the release signer does at the 0.9.4 seal, with throwaway keys in a clone of
its own ([the steps of a release seal](../release-day.md#the-rehearsal)).
Each step it could not do, or did only after a change, is a change on main
or a line below for the release signer.

## What ran

| Step | Result |
|---|---|
| A clone of `HEAD`, outside the checkout | ok |
| `VERSION` 0.9.4, committed in the clone | ok |
| The host tools, `nix build .#host-tools` | ok |
| Throwaway keys, by `nonos-ci/setup-signing-key.sh` and `nonos-ci/scratch-trust-bootstrap.sh` | ok |
| The throwaway trust anchor published in the clone | ok, after the key manifest change below |
| The image capability ceiling | ok, written with `--write` |
| `tools/nonos-preflight --profile standard` | ok: browser and nsh-attest await the seal |
| `tools/nonos-release-dry-run --keep-going` | ok but the floor approval, which the seal step signs |
| `tools/nonos-copyleft-sources --plan` | ok |
| `nix run .#seal -- --release` | stops in its first phase, at the source contents below |
| The checkout's `git status` at the end | as at the start |

The steps after the seal (the stale list it acknowledges, the aggregate root,
the floor approvals, the kernel, the loader, the image, its sums, the floor
check, the bill of materials, the copyleft sources, the release assets and
`nonos-ci/release_verify.py`) are in the rehearsal and its test, and did not
run on the trust set of this seal: the seal stopped before them.

## What changed on main

- **The flake evaluates without the trust anchor's policy.** The seal asks
  an owner who signs under another anchor to remove its policy and seal
  again. The host tools named that file as one they must be given, so
  `nix run .#seal` no longer evaluated. A build now takes the trust files its
  Rust names when they are there
  ([`inputs.py`](../../../tools/nix/inputs.py "taken when there")).
- **The key manifest is no private key.** The guard of the seal took
  `nonos-data/trust/keys/key-manifest.json` for one by its directory, so a
  seal that changed it stopped
  ([`keys.py`](../../../tools/nonos_seal/keys.py "PUBLIC")).
- **The ceiling is written by a command.** The release page asked the
  signer to write eight bytes by hand;
  `python3 scripts/check_image_ceiling.py --write` writes them.

## Lines for the release signer

- **The source contents.** The market phase of a release seal takes the
  pinned content of every source recipe. Six were not to be had: the four
  darkfi contents (drk, darkfid, darkirc, the app), which no cache, branch or
  upstream release gives and which the builds the
  [darkfi page](../../using/darkfi.md#where-this-comes-from) lists make;
  and simplex-chat and simplex-core, whose upstream binary still has its
  pinned sha256 but whose content, which holds the pins of the Debian
  closure Kali's index resolves to, came out of the same size and another
  BLAKE3 than the pinned one. The content branch the tools read, `content/linux-sources`, is
  not published. The signer brings these six into
  `NONOS_LINUX_SOURCES_CACHE` from the machine that pinned them, or the
  recipes are pinned again.
- **The version commit comes first.** Every capsule build reads `VERSION`,
  so the commit that sets 0.9.4 changes every capsule, and the seal enrolls
  them after it.
- **The kernel seed.** [`keys.py`](../../../tools/nonos_seal/keys.py "SIGNING_KEY")
  reads it where `SIGNING_KEY` says, by default under the loader's `keys`
  directory, while `setup-signing-key.sh` writes it under `.keys`. The signer
  names the path.
- **Publisher keys for the capsules never enrolled.** recon-probe, libc-test
  and cpython have none. The rehearsal made them as
  `scratch-trust-bootstrap.sh` does: `capsule-sign keygen`, then the `.pub`
  into `nonos-data/trust/keys`.
- **The key manifest.** No tool writes `key-manifest.json`, and
  `nonos-stark-enroll aggregate-root install --release` holds the trust
  anchor to it. A seal under the published anchor leaves it as it is; the
  rehearsal writes the digests of its throwaway keys there.
- **The floor.** `floor_paths.toml` declares no path yet. Its PCR 4 values
  come from booting the release loader on each family; the rehearsal signs a
  stand-in value unless given `--pcr4`, and says so.

## The production check after a seal

The production lane of `ci-build.yml` lists every program the committed
trust set no longer proves (`tools/nonos_seal/stale.py --enrolled`). Its 153
come from the enrollment at `b9c19ac940`, eleven thousand commits before
this one: the capsules have changed since, and every capsule build reads
`VERSION` and the enrolled commit. A seal enrolls the bytes the flake builds
at the sealed commit, so at that commit the lane lists none, provided the
CI machine builds the same bytes as the signing machine, which the second
build of the seal shows only for the signing machine. It is red again at the
first later commit that changes a capsule's bytes: the lane holds main to
the trust set of the last seal, and main moves on between seals. The
rehearsal runs the lane's command on the set its seal wrote (the step "the
production check on the sealed trust set"); this run did not reach it.

## Run it

```
tools/nonos-release-rehearsal --no-image     # the steps before the seal, in minutes
tools/nonos-release-rehearsal --keep         # everything; the clone and its logs are kept
```
