# nonos-ci

The scripts NONOS CI lanes call between checkout and verdict. Each one
does a single job and is invoked by name from the workflows in the
kernel repository, so what a lane does is readable here rather than
inlined in YAML.

## Provisioning

`setup-signing-key.sh` places the signing and enroll keys for a lane:
the lane secrets in production trust mode, where it refuses to run
without them, public scratch values in scratch mode, so a fork
builds and boots without access to anything real, and keys made for the
run in throwaway mode. The `production-build` lane shows that refusal
when the secrets are absent and then builds as a development build with
throwaway keys (`.github/workflows/ci-build.yml`). `scratch-trust-bootstrap.sh` mints a complete
throwaway trust chain, anchors, publisher keys, certificates,
manifests, enrollment, for scratch lanes that build and boot the whole
system without touching the committed keystore. Production lanes run
neither bootstrap: they verify the committed set instead.

## Checks

The `check-*` and `scan-*` scripts are the static battery: baseline
comparisons, capsule endpoint collision checks, feature profile
consistency, the pqclean pin, binary hygiene, and the microkernel
symbol scan. `run-static-checks.sh` drives the set.

`check-capsule-targets.py` asks make, without building, which target each
capsule is built for under each user target, and fails if any NONOS capsule
does not follow the one asked. It runs as the flake `capsule-targets`
check and in `make nonos-mk-static`.

`check-deploy-set.sh` fails if a deploy script (any `*.s.sol`,
`nox/vyper/tools/deploy_plan.py`, `nox/vyper/tools/shield_plan.py`, or a
file named for deploying under a `tools/` or `scripts/` directory) imports
or names `nox/package` or a contract file of the Solidity set there. That
set is a test reference for the differential fuzz and is never deployed;
the Vyper set in `nox/vyper` is the only deployable set. It prints one line
per finding and `check-deploy-set: N files, M findings`.
`run-static-checks.sh` runs it.

## Locally

`local-checks.sh [base]` runs the engineering checks a change passes before
review. `ci-local.sh` runs it, then every Linux job of `ci.yml`,
`verify.yml`, `long.yml`, `lean.yml` and `nox-vyper.yml`, read from the workflow files by
`ci-local.py`, so the local run and the hosted one cannot drift apart. A
step that needs the CI machine root never runs locally, and one that installs
a toolchain runs only with `--with-installs`; each is named as it is
skipped. `ci-local.py --list` names every job, and a selection such as
`ci:lint-switches` runs one.

### What a local check costs

Wall time of each fast step on a 4-core machine,
over the 20 commits before it (`B=$(git rev-parse HEAD~20)`):

| Step | Command | Time |
|---|---|---:|
| documentation | `bash nonos-ci/check-docs.sh $B` | 0.3 s |
| host signer stays on the host | `python3 scripts/check_sign_host_only.py` | 0.2 s |
| STARKs pin | `python3 tools/nonos-starks-sync --check` | 0.5 s |
| proof crates, which | `python3 -m tools.nonos_proofs_affected --base $B --list` | 9.8 s |
| path lists hold what recipes reach | `python3 nonos-ci/src_closure.py` | 3.7 s |
| capsule builds given what build scripts need | `python3 nonos-ci/build_env.py` | 0.4 s |

The proof crates step itself grows with what a unit touches: a unit that
reaches one crate, `tpm_enroll_proofs` (84 tests against a software TPM),
takes 13 s with the target of the crate warm, and a kernel change in `src/process`
reaches 31 crates. `tpm_enroll_proofs` needs `swtpm` and `tpm2-tools` on the
PATH; without `swtpm` the runner enters `nix develop`, which needs the
the inputs of the flake fetchable.

## Lanes

`build-driver-capsules.sh <user target>` builds every driver capsule for
that target through the rule of make, and any driver make leaves out with the
the cargo line of the rule, then checks the machine of each ELF. ci-build-aarch64 runs it
for `aarch64-nonos-user`.

`build-every-capsule.sh <user target> [k/n] [--recheck]` does the same for
every NONOS capsule make knows (`list-capsules.sh` asks make for them),
checking each ELF with `elf-machine.py`. A capsule that cannot build for a
target is named, with why, in `arch-reach/capsules.txt`; `--recheck` builds
only those and fails on any that builds. `check-proofs-every-arch.sh
<triple>` type-checks every proof crate, tests included, for aarch64 or
riscv64 Linux. ci-every-arch-capsules and ci-every-arch-proofs run them for
aarch64 and riscv64.

## Every architecture

`arch-reach/cfg-x86_64.txt` and `arch-reach/arch-x86_64-uses.txt` name every
kernel file outside `src/arch` that gates on x86_64 or reaches into
`crate::arch::x86_64`, with the line count and why; a row starting `GAP:` is
a feature the other architectures lack. `userland/arch_reach_proofs` holds
the tree to them exactly, so new x86_64-only code cannot land unexplained.

## Benchmarks

The `bench_*.py` suite measures boot and runtime against the pinned
baselines under `baselines/`; `bench_compare.py` turns two runs into a
verdict. Regressions fail the lane rather than becoming folklore.

## License

AGPL-3.0, like the rest of NONOS.
