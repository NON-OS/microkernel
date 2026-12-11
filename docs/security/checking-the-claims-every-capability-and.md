# Checking the security claims yourself: Every capability and control is enforced

Part of [Checking the security claims yourself](checking-the-claims.md).

## Every capability and control is enforced

`tools/nonos-cap-audit` reads the one list in `src/capabilities/types/defs.rs`.
It fails for a capability no code consults, and for an `Mk` system call missing
from the ABI registry or from the capability table (`capabilities` and
`syscalls`, [`tools/nonos_cap_audit_checks.py:54-75`](../../tools/nonos_cap_audit_checks.py#L54-L75 "syscalls")). A capability named only
inside a checker that nothing calls does not count as consulted, and neither
does a `.bit()` that builds the mask a capsule is given, under `src/userspace`
or in a `spawn.rs` (`consulted`, `tools/nonos_cap_audit_consulted.py`). Nor
does a constant made from a bit, such as `CAP_ENTROPY`, until some line other
than a `use` reads it (`used_elsewhere`, `tools/nonos_cap_audit_alias.py`).
`IO`, `Hardware` and `Entropy` are on its `UNENFORCED` list, known to enforce
nothing, and a fourth one fails it (`UNENFORCED`, `tools/nonos_cap_audit_checks.py`).

```sh
python3 tools/nonos-cap-audit
```

At this commit it passes and exits 0:

```text
capabilities: 37 declared, 34 consulted, 3 known unenforced
syscalls: 117 Mk numbers, all gated and named
```

`IO` gates nothing, and the `capability_table` of the kernel says so
([`src/capabilities/types/defs.rs:20-21`](../../src/capabilities/types/defs.rs#L20-L21 "CoreExec")). `can_read` and `can_write`, the
checkers that read it, are called from nowhere
([`src/syscall/caps/checks/fs.rs:21-27`](../../src/syscall/caps/checks/fs.rs#L21-L27 "can_read")). The attest refusal probe builds its
`with_io` mask from it (`src/userspace/attest_refusal/probe.rs:30`), which once
counted as consulting it. `--self-test` runs the audit on fixtures that tell
such a mask from a gate. A failing run prints a problem line for each finding
and exits 1. No make target, workflow or flake check runs
this tool.

`scripts/check_unenforced.py` asks the same of every control. It lists three
shapes: a gate-shaped function nothing calls, a policy constant in the security
source trees nothing reads, and a line that logs what it would refuse
(`uncalled_gates`, `unread_policy` and `logs_not_refuses`,
[`scripts/unenforced_scan.py:61-71`](../../scripts/unenforced_scan.py#L61-L71 "logs_not_refuses")). The list is held to
`scripts/baselines/unenforced.txt`, which may only lose rows, and a new site
fails it (`run`, [`scripts/gate.py:58-91`](../../scripts/gate.py#L58-L91 "run")).

```sh
python3 scripts/check_unenforced.py
python3 scripts/check_unenforced.py --list
```

At this commit the first passes and exits 0:

```text
unenforced: 74 sites, 15 closed since the baseline, 0 new
```

An earlier run reported `allows_write`, in the AMD-Vi device table code, as a
new control called from nothing; `stray_writer` now calls it
([`src/arch/x86_64/iommu/amd_vi/dte.rs:73-75`](../../src/arch/x86_64/iommu/amd_vi/dte.rs#L73-L75 "stray_writer")). `--list` prints all 74 sites,
`can_read`, `can_write` and `can_hardware` among them.

`scripts/check_cap_parity.py` compares the bits of the kernel with the two userland
tables a capsule names them through (`KERNEL_BITS`, `USER_BITS` and
`MANIFEST_BITS`, [`scripts/check_cap_parity.py:38-40`](../../scripts/check_cap_parity.py#L38-L40 "MANIFEST_BITS")).

```sh
python3 scripts/check_cap_parity.py
```
