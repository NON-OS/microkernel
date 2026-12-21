# The self-test: the report, dropped rows and the checker

This page covers the report the checker writes, the rows it dropped, what lies outside what a capsule can attack, and how the checker is held to account.

## The report

`--out` holds `report.txt` and `report.json`, the same records in two forms. The first line of the text names the format and its version, `nonos-attack-suite-report v1`
([`FORMAT`](../../nonos-ci/attack_suite/report.py#L26 "FORMAT"), [`REPORT_VERSION`](../../nonos-ci/attack_suite/rules.py#L22 "REPORT_VERSION")).
The version is raised when a record changes shape.

| record | fields |
|---|---|
| `format` | `name`, `version` |
| `scope` | `boots`: the boots whose attacks were judged |
| `log` | `path`, `sha256` of the log as read |
| `dropped` | `attack`, `since`, `reason` |
| `attempt` | `attack`, `verdict` (`refused` or `ESCAPED`), `how`, `kernel` (the kernel line, or null) |
| `note` | `text`: an `[ATTACK-NOTE]`, an attack the suite does not know, or a dropped attack that was shown |
| `row` | `row`, `proven` |
| `fail` | `reason` |
| `result` | `pass` |

`attack_suite_check.py --list` prints every attack, row and dropped row
([`--list`](../../nonos-ci/attack_suite/options.py#L34 "add_argument")). [`--boot NAME`](../../nonos-ci/attack_suite/options.py#L29 "add_argument")
judges the logs for the attacks of that boot alone.

## Dropped rows

Two rows the suite once expected cannot be shown on any self-test boot. Each keeps its
date and reason in [`DROPPED`](../../nonos-ci/attack_suite/dropped.py#L23 "DROPPED") and in every report:

- `kernel-replay`, since 2026-10-24. The loader rollback floor needs a TPM counter, and
  under QEMU the floor reads Unprotected, so an older signed kernel would boot
  (`nonos-bootloader/src/boot/crypto/rollback/floor.rs`). The floor rule is proven on the
  host instead, in `boot_proofs` (`floor_rule_tests`, `floor_pair_tests`,
  `floor_shadow_tests`), and the sequence of the pair against swtpm in `tpm_enroll_proofs`
  (`floor_tests`, `floor_shadow_tests`).
- `chainload`, since 2026-10-24. The loader has no chainload path to attack: its shell
  launcher starts no image
  ([`load_and_start_image`](../../nonos-bootloader/src/boot/shell/launch.rs#L40-L44 "load_and_start_image")).

## Outside what a capsule can attack

A capsule cannot put the TPM into dictionary-attack lockout, so the suite has no row for it.
The kernel builds every TPM command with a fixed authorisation, and no capsule can map the
The registers of TPM (`Hardware::Tpm` in the ACPI region rule,
`src/hardware/broker/mmio/forbidden_tpm.rs`). Another operating system on the same machine
(adversary A3) can do it, and after `MkTpmOwner` seals the lockout authorisation it lasts
until the TPM recovery time passes, with attestation stopped meanwhile. A3 can already
clear the TPM from the firmware. See
[Rollback floor authorisation](rollback-floor-authorisation-owner.md#owner-and-lockout-authorisations).

## How the checker is held to account

- **Its mutants.** `attack_suite_check.py --mutants --log ...` makes mutants of a passing
  log, applied to each log on its own, and every one must fail. The lines of each attack are
  removed, its first refusal is flipped to ESCAPED, its refusals are emptied of how, and
  its errnos are renamed. The needed refusal of each row is reworded. An escape is said
  without its colon, and an attack line is split mid-word. The trap of the fault is moved to another pid, the log
  is cut at the trap, a kernel panic is appended, and the fault is replaced by a line
  claiming its refusal. A mutant that still passes is a rule that bites on nothing,
  and fails the run ([`nonos-ci/attack_suite/mutants.py:44`](../../nonos-ci/attack_suite/mutants.py#L44 "transforms"),
  [`mutant_run`](../../nonos-ci/attack_suite/selfcheck.py#L44-L52 "mutant_run")).
- **Its tests.** `--self-test`, run by the flake
  [`tools/nix/checks.nix:426`](../../tools/nix/checks.nix#L426 "attack_suite_check") check, runs the unit tests
  in `nonos-ci/attack_suite/test_*.py`, then the mutants of a synthetic log written for
  that purpose (`sample.py`), which no report presents as those of a boot
  ([`self_test`](../../nonos-ci/attack_suite/selfcheck.py#L55-L59 "self_test")).
- **Fuzzing.** The serial log is untrusted: a guest can print anything into it.
  `test_fuzz.py` feeds the checker seeded garbage, garbage spliced into a passing log,
  logs cut mid-line, and random deletions
  ([`test_fuzz.py`](../../nonos-ci/attack_suite/test_fuzz.py#L39 "test_garbage_never_crashes_and_never_passes"),
  [`test_fuzz_cuts.py`](../../nonos-ci/attack_suite/test_fuzz_cuts.py#L30 "test_losing_a_line_the_pass_rests_on_never_passes")). It
  must never crash or pass on garbage. A log that lost a line the pass rests on must
  fail, whatever else it lost, and a capsule log cut at or before the end of its trap
  must fail.
- **The kernel mutants.** `verification/mutants.json` holds three kernel builds, each
  with one rule the attacker tests taken out
  ([`ipc-service-gate`](../../verification/mutants.json#L52 "name"),
  [`ipc-inbox-gate`](../../verification/mutants.json#L59 "name"),
  [`register-right`](../../verification/mutants.json#L66 "name")). Each names the `[ATTACK] cap-escape ESCAPED` line the capsule boot
  must then print ([A removed control is noticed](checking-the-claims-a-removed-control.md)).
