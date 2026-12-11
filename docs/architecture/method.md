# Method: how the numbers were measured

Every number in this review comes from one of the scripts on this page or on [method-checks.md](method-checks.md), run against a clean checkout of `551bbd34`. The scripts read only. To regenerate a figure, save the script, check out the commit and run it as shown.

## Counting lines

Two counts are given everywhere a size matters.

- **phys**: physical lines, what `wc -l` prints. This is the number most project documents use.
- **code**: physical lines minus blank lines, lines that hold only a `//` comment, and `/* ... */` comment blocks. Every source file in `src/` opens with the same fifteen-line AGPL header, so across 7,676 files about 115,000 of the 396,916 phys lines are licence text. code lines are the fairer measure of what a reviewer or a prover has to read.

Only `*.rs` and `*.S` files under `src/` are counted. The 9 `.inc` assembler includes, 9 `.h` headers and 2 `.c` files under `src/` are left out. Seven of the includes belong to `src/arch/x86_64/asm/`; the C files and three headers are the PQClean support in `src/crypto/pqclean_support/`, and `build.rs:42-43` also compiles ML-KEM and ML-DSA from `third_party/pqclean/` into the kernel. That C code is part of the current ring 0 and is counted separately in [13-migration-plan.md](13-migration-plan.md).

### Script 1: per-subtree totals (`measure.sh`)

```sh
#!/bin/sh
# Usage: measure.sh <repo-root>
# Physical lines of *.rs, *.S and *.s under src/, per subtree to depth 4.
root=${1:-.}; cd "$root" || exit 1
echo "# total"
find src -type f \( -name '*.rs' -o -name '*.S' -o -name '*.s' \) | xargs cat | wc -l
find src -type f -name '*.rs' | wc -l
echo "# per subtree: lines files path"
find src -type f \( -name '*.rs' -o -name '*.S' -o -name '*.s' \) -print0 | xargs -0 wc -l | grep -v ' total$' |
awk '{n=$1; p=$2; split(p,a,"/"); d=""; for(i=2;i<length(a) && i<=5;i++){ d=(d==""?a[i]:d"/"a[i]); L[d]+=n; F[d]++ } if(length(a)==2){L["(root files)"]+=n;F["(root files)"]++}}
END{for(k in L) printf "%d %d %s\n", L[k], F[k], k}' | sort -k3
```

At `551bbd34` it prints a total of 396,916 lines (`*.rs` and `*.S`) in 7,648 `.rs` files plus 28 `.S` files. The commonly quoted figure of about 395K lines of Rust in 7,648 files is the `.rs` part of the same count.

### Script 2: classification totals (`classify.py`)

The classification of [04-classification.md](04-classification.md) is a table of path prefixes under `src/`, each with an outcome class and a destination. The table is [classes.tsv](classes.tsv), beside that document. Each file takes the row of its longest matching prefix.

```python
#!/usr/bin/env python3
"""Sum lines of src/**/*.rs and src/**/*.S by classification.

Usage: python3 -I classify.py <repo-root> <classes.tsv> [--dirs]

Two counts per file:
  phys  physical lines, what `wc -l` prints;
  code  lines left after removing blank lines, lines that hold only a //
        comment (Rust) or a # / // comment (assembly), and /* ... */ blocks.
Each file takes the class of the longest prefix in classes.tsv that matches
its path under src/ by whole components. Under src/hardware, a *_capsule
directory with no row of its own is U:init, except its client/ and protocol/
subdirectories, which are D unless the capsule is one of LIVE_CLIENTS.
"""
import os, sys, collections

rules = {}

def load(table):
    for line in open(table, encoding='utf-8'):
        if not line.strip() or line.startswith('#'):
            continue
        p, c, d = line.rstrip('\n').split('\t')
        rules[p] = (c, d)

LIVE_CLIENTS = {'nvme_capsule', 'ahci_capsule', 'virtio_blk_capsule', 'usb_msc_capsule'}

def classify(rel):
    parts = rel.split('/')
    best = None
    for i in range(len(parts), 0, -1):
        k = '/'.join(parts[:i])
        if k in rules:
            best = (k, rules[k])
            break
    if parts[0] == 'hardware' and len(parts) > 2 and parts[1].endswith('_capsule'):
        if best is None or '/' not in best[0]:
            if parts[1] in LIVE_CLIENTS:
                return ('U', 'storage' if parts[2] in ('client', 'protocol') else 'init')
            if parts[2] in ('client', 'protocol'):
                return ('D', 'dead')
            return ('U', 'init')
    return best[1] if best else ('?', '?')

def counts(path):
    phys = code = 0
    in_block = False
    for raw in open(path, encoding='utf-8', errors='replace'):
        phys += 1
        s = raw.strip()
        if in_block:
            if '*/' in s:
                in_block = False
                s = s.split('*/', 1)[1].strip()
                if not s:
                    continue
            else:
                continue
        if s.startswith('/*'):
            if '*/' not in s[2:]:
                in_block = True
            continue
        if not s or s.startswith('//') or (path.endswith('.S') and s.startswith('#') and not s.startswith('#include') and not s.startswith('#define')):
            continue
        code += 1
    return phys, code

def main():
    root, table = sys.argv[1], sys.argv[2]
    load(table)
    phys = collections.Counter(); code = collections.Counter(); files = collections.Counter()
    dest = collections.Counter(); by = collections.Counter()
    for dp, dn, fn in os.walk(os.path.join(root, 'src')):
        for f in fn:
            if not (f.endswith('.rs') or f.endswith('.S')):
                continue
            full = os.path.join(dp, f)
            rel = os.path.relpath(full, os.path.join(root, 'src'))
            p, c = counts(full)
            cls, d = classify(rel)
            phys[cls] += p; code[cls] += c; files[cls] += 1; dest[(cls, d)] += p
            parts = rel.split('/')
            by[(cls, '/'.join(parts[:2]) if len(parts) > 2 else parts[0])] += p

    print('class phys code files')
    for k in 'KRUDX?':
        if files[k]:
            print(k, phys[k], code[k], files[k])
    print('total', sum(phys.values()), sum(code.values()), sum(files.values()))
    print('x86_64-compiled (all but X)', sum(v for k, v in phys.items() if k != 'X'),
          sum(v for k, v in code.items() if k != 'X'))
    print('\nby class and destination (phys)')
    for (k, d), n in sorted(dest.items(), key=lambda x: (x[0][0], -x[1])):
        print(k, d, n)
    if '--dirs' in sys.argv:
        print('\nby class and subtree, 800 phys lines or more')
        for (k, s), n in sorted(by.items(), key=lambda x: (x[0][0], -x[1])):
            if n >= 800:
                print(k, s, n)

if __name__ == '__main__':
    main()
```

Run as `python3 -I classify.py <repo-root> classes.tsv --dirs`. At `551bbd34` it prints:

```
class phys code files
K 134781 68469 2623
R 51949 27531 935
U 96019 49693 1926
D 67067 41054 1161
X 47100 22897 1031
total 396916 209644 7676
x86_64-compiled (all but X) 349816 186747
```

## More methods

[method-checks.md](method-checks.md) holds the per-module table, the ring-0 budget, the system call count, the dead-code search, the citation check and the audit repository the findings were read from.
