# Method: classification totals

The script that sums the lines of `src/` by outcome class.

## Script 2: classification totals (`classify.py`)

The classification of [04-classification.md](04-classification.md) is a table of path prefixes under `src/`, each with an outcome class and a destination. The table is [classes.tsv](classes.tsv), beside that document ([its column header](classes.tsv#L1 "prefix")). Each file takes the row of its longest matching prefix.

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
