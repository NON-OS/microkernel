# 0.9.4 reproducibility: what is shown the same bytes, and what is not yet

Row SC-4 of [security.md](security.md) asks that a second machine rebuild
the release to the same digest. This page says where each part of that
stands. A part counts as shown only when a build of it ran twice from one
commit on a named machine and every file came out the same; a check that
exists but has not run on main shows nothing yet. Each part names the
command that shows it.

## Shown today

None of the whole builds, the image, the release outputs or the tool
packs, has been run twice on main to the same bytes yet. The last recorded
comparison, two builds of commit cb91f77aab, differed in 136 bytes; the two
causes, the GPT GUIDs and the clock of the FAT, are fixed since (row SC-4).

What is held on every change is the tools that write and compare the
builds. Their tests run in the flake checks:

| What | Held to | Tests |
|---|---|---|
| The bill of materials | two builds of one checkout write the same bytes: other hash seed, other directory, files written in the other order; no time, serial number, clock or random source in it (commit ffebe6186) | `tools/nonos_sbom/test_reproducible.py` |
| The licence column of every source | each source, tool and flake input names its licence (commit 85659c6a2) | `tools/nonos_sbom/test_source_licences.py` |
| The comparison of two builds | each file, GPT region or partition that differs is named; a pack is compared file by file | `tools/nonos_image_twice/test_diff.py`, `tools/nonos_image_twice/test_packs.py`, `tools/nonos_image_twice/test_release.py` |

## Not shown yet, and the command for each

Each runs on one machine from a clean checkout of main. A run counts once
its log names the commit, the machine and the result line.

| Part | Command | Where it stands |
|---|---|---|
| The two test-image packs, java-test and r-test | `tools/nonos-image-twice --packs` (`--pack java-test` or `--pack r-test` for one alone) | queued as job 077 on the image host, at most 2 hours and 50 GB of disk; passes on `2 packs the same bytes twice` |
| The development image of the standard profile | `make twice PROFILE=standard` | queued as job 075 on the image host, after 077 |
| The release outputs of the standard profile, unsigned | `tools/nonos-image-twice --release standard` | not run; the sha256 of each file goes to `target/image-twice/release-standard.json`, to compare with a second machine |
| The bill of materials, as the flake builds it | `tools/nonos-image-twice --release standard --attr sbom` | not run; needs the git sources the bill reads, which a machine with no git access cannot fetch |
| The bootloader | `make nonos-mk-verify-reproducible-boot` | not run on main |
| What comes before signing, from two clean trees | `tools/nonos-repro-twice` | not run on main |
| The release image on a second machine | the release procedure check of `nonos-build.json` (row SC-4) | no second machine has rebuilt a release tree |

The flake output `default` is also built on three platforms in CI and
compared there (`.github/workflows/ci-reproducible.yml`). The verdict of
that workflow is not kept in the tree, so it is not counted here.

## How a result is added

When a run ends, its row moves to the table above with the commit, the
machine, the job and the result line. When a run names a file that
differs, the row stays here with that file named, until a build that
gives the same bytes lands and runs again.
