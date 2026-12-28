# The 0.9.4 release checklist

Every step from a green main to a published 0.9.4, in the order
`nonos-ci/release_procedure.py` walks them
([`plan.py:32`](../../../nonos-ci/release_procedure/plan.py#L32 "STEPS")), each
with the command that checks it or who does it. Three kinds of step:

- **check**: a command anyone runs on a host. The procedure runs every one;
  the command beside it is the one it runs.
- **image host**: a run on the booted image of the commit, or a job on the
  KVM host, handed back to the procedure.
- **owner**: only the owner does it. The procedure stops there and never
  writes `VERSION`, tags, seals, signs or publishes.

The whole walk, first on a development image, then on the sealed release
image:

```
python3 nonos-ci/release_procedure.py --list
python3 nonos-ci/release_procedure.py --image <dev nonos.img> --dev-image
python3 nonos-ci/release_procedure.py --image <sealed nonos.img> --live
python3 nonos-ci/release_procedure.py --image <sealed nonos.img> --live --from <step>
```

A live run stops at the first step that is not passed and goes on with
`--from`. Each command writes its log to `target/release-procedure/<commit>/`.

## The version and the seal

| Done | Step | Rows | Who | Command, or what to do |
|---|---|---|---|---|
| [ ] | tree | cut | check | `git status --porcelain --untracked-files=no` is empty and `HEAD` is `origin/main` |
| [ ] | version | REL-3 | **owner** | set `VERSION` to `0.9.4` in a commit of its own, landed through the lane |
| [ ] | seal | REL-5, REL-9 | **owner** | `nix run .#seal -- --release`, after `tools/nonos-release-dry-run --keep-going` names no missing step; the signing steps are below |
| [ ] | signers | REL-5 | **owner** | `nonos-ci/release-allowed-signers` committed with the release key: one line `<identity> namespaces="git,nonos-receipt,nonos-image" ssh-ed25519 <public key>`; without it no image signature counts |
| [ ] | image signature | REL-5 | **owner** | from `target/release/<profile>`, `ssh-keygen -Y sign -f <release key> -n nonos-image IMAGE-SHA256SUMS`, which writes `IMAGE-SHA256SUMS.sig`; the sums step refuses a release image without it |

What the seal needs of the owner, in the order of
[the steps of a release seal](../release-day.md):

| Done | What | Who |
|---|---|---|
| [ ] | the release keys at the paths `tools/nonos_seal/keys.py` names, on the signing machine | **owner** |
| [ ] | the image capability ceiling written into the trust set (`python3 scripts/check_image_ceiling.py --regen` names the bytes) | **owner** |
| [ ] | the capsule certificates signed by the trust anchor with both keys | **owner**, through the seal |
| [ ] | the boot aggregate root signed: `nonos-stark-enroll aggregate-root sign`, then the seal again | **owner** |
| [ ] | the kernel signed with both kernel keys under the rollback index of `nonos.toml` | **owner**, through the seal |
| [ ] | the boot-root record signed with the device policy key, when it changed | **owner**, through the seal |
| [ ] | Secure Boot signing of the production loader, for hardened and airgapped | **owner**, through the seal |
| [ ] | the rollback floor approvals: boot each platform family, record its PCR 4, sign with `nonos-policy-approve floor` | **owner** |
| [ ] | the second build of the kernel and the loader on the signing machine, compared byte for byte | the seal |

The seal leaves its output in the checkout under `nonos-data/trust`,
`nonos-data/market` and `nonos-data/models`. Land it in a commit through the
lane: the tag carries that trust set, and the production build of the tag
checks it. Every step below runs at that commit, from
`--image <sealed nonos.img> --from static`.

## Before the cut

| Done | Step | Rows | Who | Command, or what to do |
|---|---|---|---|---|
| [ ] | static | S3 | check | `nix build --no-link -L .#checks.x86_64-linux.<name>` for every `static-*` check of `tools/nix/checks.nix` |
| [ ] | holes | S4 | check | `python3 tools/ratchets/proof_holes.py` |
| [ ] | image | S1 | check | the image of this commit named with `--image`; its sha256 goes into the run record |
| [ ] | selftest | S2, SEC-5 | image host | `make selftest` on the booted image of this commit, then `python3 nonos-ci/attack_suite_check.py --log <each lane log>` |
| [ ] | table | REL-4 | check | every row of [the release gates](../0.9.4-gates.md) reads passed on every page that names it |
| [ ] | ledger | SEC-6 | check | no finding of [holes.md](../../security/holes.md) open at high or critical |
| [ ] | triage | SEC-4 | check | `python3 nonos-ci/fuzz_triage.py --root .` |
| [ ] | advisories | REL-2 | check | `python3 nonos-ci/advisory_check.py --root .` |
| [ ] | preflight | REL-9 | check | `python3 tools/nonos-preflight`: no capsule awaiting the release seal |
| [ ] | dev only | REL-9 | check, by hand | the drive service is in the dev image only: `grep -c nonos-capsule-drives tools/nix/profiles.json` counts the two lines of the `dev` profile alone, so a release image has no drive service and Files draws no USB drive card; the procedure does not run this one |
| [ ] | notes | REL-3 | check | `python3 tools/release_notes/notes.py <last release tag> HEAD --check` reports 0 commits in other |
| [ ] | changelog | REL-3 | check | `CHANGELOG-0.9.4.md` is there for the version in `VERSION` |
| [ ] | gate | REL-8 | image host | `tools/kvm-host/gate.sh <commit>`; hand its `summary.txt` back with `--gate-summary` |
| [ ] | soak | REL-7 | image host | 24 hours under load on the image of this commit with no crash |

## The cut

| Done | Step | Rows | Who | Command, or what to do |
|---|---|---|---|---|
| [ ] | cut | REL-3 | **owner** | run the cut-release workflow with the version and the commit that carries the sealed trust set (`.github/workflows/cut-release.yml`); it tags only a green commit |

## After the cut

| Done | Step | Rows | Who | Command, or what to do |
|---|---|---|---|---|
| [ ] | floor | REL-5 | check | `python3 tools/nonos-release-floor-check --image <sealed nonos.img>` |
| [ ] | sums | REL-5 | check | `IMAGE-SHA256SUMS` and `IMAGE-BLAKE3SUMS` hold, checked with `sha256sum` and `b3sum` as a user does, and `IMAGE-SHA256SUMS.sig` is a `nonos-image` signature by the release key |
| [ ] | sbom | SC-3 | check | `python3 -m nonos_sbom.image --artifacts <nix build .#standard> --image <sealed nonos.img>`, through the procedure with `--artifacts` |
| [ ] | rebuilt | SC-4 | image host | a second machine runs `nix build .#<profile>` at this commit; its `nonos-build.json` goes back with `--rebuilt` and the machine with `--rebuilder` |
| [ ] | run | REL-6 | image host | the recorded run of the sealed image, booted, with its log and the image sha256 |
| [ ] | image upload | REL-5 | **owner** | from `target/release/<profile>`, `gh release upload v0.9.4 nonos.img nonos.iso IMAGE-SHA256SUMS IMAGE-SHA256SUMS.sig IMAGE-BLAKE3SUMS` once the release workflow has published the release; the procedure does not run this one |
| [ ] | assets | REL-5 | image host | download every asset of the release, the image and its sums with them; `python3 nonos-ci/release_verify.py <their directory>`, through `--assets` |
| [ ] | bundle | REL-4 | check | the table, the notes and the sums of this run, written to its `bundle/` |
| [ ] | publish | REL-4, REL-5 | **owner** | make public the signed images, the sums, the notes and the bundle |

## Owner-only

`VERSION`, the tag, the seal, every signature and key, the rollback floor
approvals and the publish belong to the owner alone. No lane writes them, and
the procedure stops at each one
([release procedure](../../../nonos-ci/release_procedure/README.md)).
