# Method: how the numbers were measured

Every number in this review comes from one of the scripts on this page or on [method-checks.md](method-checks.md), run against a clean checkout of `551bbd34`. The scripts read only. To regenerate a figure, save the script, check out the commit and run it as shown.

## Counting lines

Two counts are given everywhere a size matters.

- **phys**: physical lines, what `wc -l` prints. This is the number most project documents use.
- **code**: physical lines minus blank lines, lines that hold only a `//` comment, and `/* ... */` comment blocks. Every source file in `src/` opens with the same fifteen-line AGPL header, so across 7,676 files about 115,000 of the 396,916 phys lines are licence text. code lines are the fairer measure of what a reviewer or a prover has to read.

Only `*.rs` and `*.S` files under `src/` are counted. The 9 `.inc` assembler includes, 9 `.h` headers and 2 `.c` files under `src/` are left out. Seven of the includes belong to `src/arch/x86_64/asm/`; the C files and three headers are the PQClean support in `src/crypto/pqclean_support/`, which [build.rs](../../build.rs#L172 "pqclean_support") adds to the C include path, and [compile_pqclean_mlkem](../../build.rs#L118 "compile_pqclean_mlkem") and [compile_pqclean_mldsa](../../build.rs#L199 "compile_pqclean_mldsa") also compile ML-KEM and ML-DSA from `third_party/pqclean/` into the kernel. That C code is part of the current ring 0 and is counted separately in [13-migration-plan.md](13-migration-plan.md).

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

## Parts

- [Script 2: classification totals (`classify.py`)](method-classify.md)
- [Tables, budgets and checks](method-checks.md)

[method-checks.md](method-checks.md) holds the per-module table, the ring-0 budget, the system call count, the dead-code search, the citation check and the audit repository the findings were read from.
