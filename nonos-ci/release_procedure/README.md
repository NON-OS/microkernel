# The release procedure

`nonos-ci/release_procedure.py` walks a release from a green main to a
published image, in the order of
[release-process.md](../../docs/roadmap/release-process.md). It runs every
check this host can run, prints each job the evidence bench runs, and stops
at each step that belongs to the owner. It never signs, seals, tags, writes
`VERSION` or publishes.

```
python3 nonos-ci/release_procedure.py --list
python3 nonos-ci/release_procedure.py --hands      the owner and bench checklist
python3 nonos-ci/release_procedure.py --image <dev nonos.img> --dev-image     a dry run
python3 nonos-ci/release_procedure.py --image <sealed nonos.img> --live      a release
python3 nonos-ci/release_procedure.py --image <sealed nonos.img> --live --from floor
```

## How it works

The steps and the rows each serves are one table,
[`plan.py:32`](plan.py#L32 "STEPS"): the tree at origin/main, the
version and the seal (owner), whose trust set lands before anything
is judged, S3, S4, S1, S2 (bench), the release table, the holes
ledger (SEC-6), the fuzz triage (SEC-4), the advisories (REL-2), the
seal drift (REL-9), the notes and the plain-English changelog of the
version in `VERSION` (REL-3), the full gate and the soak (bench), the
cut (owner), the floor approval and the sums of the image
(REL-5), the bill of materials of the image (SC-3, from the artifact
tree given with `--artifacts`), the same tree rebuilt by a second
machine (SC-4, its `nonos-build.json` given with `--rebuilt` and the
machine named with `--rebuilder`), the
recorded run (bench), the published assets (REL-5, read back with
`--assets`), the bundle of the table (REL-4) and the publish (owner).

Each step ends in one verdict ([`walk.py:33`](walk.py#L33 "verdict")):
passed, failed (the tree or a tool is broken), blocked (a row is not yet
met), owner, bench or skipped. Only a check passes; an owner or bench step
never does. A dry run goes through every step and exits 1 only on a failed
check; a live run stops at the first failed, blocked, owner or bench step
([`walk.py:45`](walk.py#L45 "walk")) and goes on with `--from`. A live run
refuses `--dev-image` and `--skip`
([`options.py:53`](options.py#L53 "parse")).

A row of the table passes only by the word passed on every page that names
it ([`table.py:53`](table.py#L53 "passed")). A finding of the ledger is high
when its severity starts with high or critical, and open until it is fixed
in this tree ([`holes.py:40`](holes.py#L40 "open_high")). On a development
image the floor check has to refuse
([`checks_image.py:36`](checks_image.py#L36 "floor")).

Every command writes its whole output to a log in the run directory,
`target/release-procedure/<commit>/` unless `--out` names another, beside
`summary.txt` (one line per step), `notes.md` and `bundle/`.

## Limits

- The bench steps print their job. Two are read back: the full gate, from
  the `summary.txt` of `tools/kvm-host/gate.sh` given with `--gate-summary`,
  and the published assets, from the directory given with `--assets`. A live
  run stops at every other bench step.
- The procedure checks the image it is given; it does not prove the image
  was built from the commit checked out.
- S3 builds every `static-*` check of `tools/nix/checks.nix` with `nix
  build`: the tree, hygiene, ABI, release trust and evidence checks,
  where row S3 of [0.9.4-gates.md](../../docs/release/0.9.4-gates.md)
  names the tree check alone, which took 5,024 s on the runner by that
  row on 2026-12-20. `--skip static` leaves it out of a dry run, reported
  as skipped.

## Check it yourself

```
python3 -m unittest discover -s tools/nonos_release_tests -t tools -p 'test_procedure*.py'
python3 nonos-ci/release_procedure.py --image <dev nonos.img> --dev-image --skip static
```
