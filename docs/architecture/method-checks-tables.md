# Method: tables and budgets

Scripts 3 and 4: the per-module table and the ring-0 budget.

## Tables and budgets

### Script 3: per-module table (`bymodule.py`)

```python
#!/usr/bin/env python3
"""Per top-level module of src/: phys and code lines, files, phys lines per class.
Usage: python3 -I bymodule.py <repo-root> <classes.tsv>  (classify.py beside it)"""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import classify as C
root = sys.argv[1]
C.load(sys.argv[2])
row = collections.defaultdict(collections.Counter)
for dp, dn, fn in os.walk(os.path.join(root, 'src')):
    for f in fn:
        if not (f.endswith('.rs') or f.endswith('.S')):
            continue
        full = os.path.join(dp, f)
        rel = os.path.relpath(full, os.path.join(root, 'src'))
        top = rel.split('/')[0] if '/' in rel else '(crate root)'
        p, c = C.counts(full)
        k, _ = C.classify(rel)
        r = row[top]; r['phys'] += p; r['code'] += c; r['files'] += 1; r[k] += p
print('| module | phys | code | files | K | R | U | D | X |')
print('|---|---:|---:|---:|---:|---:|---:|---:|---:|')
for top, r in sorted(row.items(), key=lambda x: -x[1]['phys']):
    print(f"| {top} | {r['phys']} | {r['code']} | {r['files']} | " + ' | '.join(str(r[k]) for k in 'KRUDX') + ' |')
```

Its output is the table in [01-current-state.md](01-current-state.md).

### Script 4: the ring-0 budget (`budget.py`)

The target of [13-migration-plan.md](13-migration-plan.md) is a sum of per-area budgets. The script checks that the areas add up to the K and R totals of today from `classify.py` and prints the table that document shows.

```python
#!/usr/bin/env python3
"""Ring-0 budget: the K and R physical lines of today per area (from classify.py),
and the target for each area after the migration. Prints a markdown table."""
rows = [
 # (area, K today, R today, target, basis of the target)
 ("arch: x86_64 privileged core and arch-neutral layers", 33923, 0, 33923, "unchanged"),
 ("arch: ACPI parser and tables, hypervisor, duplicate IDT, time", 0, 18536, 5450, "fixed-table reader 2,000; SynIC and hypercall setup 800; time 2,500; ACPI glue 150; duplicate IDT deleted"),
 ("boot", 3044, 0, 3044, "unchanged"),
 ("bus", 0, 1181, 0, "enumeration in drivers/pci; BAR assignment and AER to devmgr"),
 ("capabilities", 1327, 0, 2500, "object table, derivation tree, classes"),
 ("crypto (RNG, entropy, constant time, core)", 3797, 0, 3797, "unchanged"),
 ("drivers/pci", 7196, 0, 6200, "statistics and duplicate tables removed"),
 ("entry, crate root, time, log", 1689, 0, 1689, "unchanged"),
 ("hardware/broker", 16189, 11018, 11000, "mechanism only (10-target-device-authority.md)"),
 ("interrupts", 5236, 0, 5236, "unchanged"),
 ("ipc", 1511, 0, 1800, "endpoints, notifications, capability transfer"),
 ("kernel_core: init and stacks", 2509, 0, 2509, "unchanged"),
 ("kernel_core: capsule_spawn", 0, 2765, 600, "verdict, pinned table, measurement at start, flat init image"),
 ("kernel_core: surface_registry", 0, 4637, 0, "replaced by MemoryObject, counted under memory"),
 ("memory", 20285, 2193, 21835, "live allocators and paging; MemoryObject and page-table pool 800; sealed-page digests 150; guard and protection residue 600"),
 ("process: core, scheduler, exit, entry, caps", 10618, 0, 10618, "unchanged"),
 ("process/foreign", 0, 4842, 1500, "syscall-redirect and fault endpoints, register read and write, cross-space copy"),
 ("process/signal", 0, 2057, 150, "fault kind to exit code"),
 ("sched", 92, 0, 92, "unchanged"),
 ("security: hardening, ceiling, observability, boot session, random", 3055, 0, 3055, "unchanged"),
 ("security: attest_registry, zerostate", 0, 1166, 700, "append-only measurement log and root 400; RAM wipe 300"),
 ("security: PCR 14 extend at locality 1 (new)", 0, 0, 300, "one TPM command path, from the 5,674-line driver of today"),
 ("smp", 5216, 0, 5216, "unchanged"),
 ("sys", 5203, 941, 4800, "duplicate APIC init merged (-700); clock-page writer 300"),
 ("syscall", 12995, 2613, 5500, "46 calls: handlers 4,000, decode and check 1,500"),
 ("usercopy", 896, 0, 896, "unchanged"),
]
K = sum(r[1] for r in rows); R = sum(r[2] for r in rows); T = sum(r[3] for r in rows)
print("| Area | K today | R today | Target | Basis |")
print("|---|---:|---:|---:|---|")
for a, k, r, t, b in rows:
    print(f"| {a} | {k:,} | {r:,} | {t:,} | {b} |")
print(f"| **Total** | **{K:,}** | **{R:,}** | **{T:,}** | |")
print(f"\ncheck: K={K} (classify.py 134781), R={R} (classify.py 51949)")
print(f"target code lines at the K ratio of today 68469/134781: {round(T*68469/134781):,}")
```
