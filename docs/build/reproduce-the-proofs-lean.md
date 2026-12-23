# Reproduce the proofs: Lean, the extraction and the evidence file

Steps 1 to 3: check the Lean specification, extract the Rust of the kernel into Lean, and check the evidence file; part of [Reproduce the proofs](reproduce-the-proofs.md).

## 1. The Lean specification

Install `elan`, the Lean toolchain manager, without a default toolchain; the `lean-toolchain` file of the directory selects Lean 4.15.0 by itself.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://elan.lean-lang.org/elan-init.sh | sh -s -- -y --default-toolchain none
export PATH="$HOME/.elan/bin:$PATH"

cd verification/lean
lake build                      # builds every theorem; no output beyond "Build completed" means it checks
./proof-corpus-root.sh          # builds again, then refuses unless the axiom profile is clean
```

`proof-corpus-root.sh` fails if any theorem `AxiomProfile.lean` names depends on an axiom outside `propext`, `Classical.choice` and `Quot.sound` ([STANDARD](../../verification/lean/check_axiom_profile.py#L36 "STANDARD"); `sorryAx` included), if a theorem it names has no record in the output, or if any source in the corpus declares an axiom or writes `sorry`. `check_axiom_profile.py` reads the bracketed axiom list of each theorem; Lean quotes only the name of the theorem, so a check of the quoted names passed every axiom until NKA-2026-014. `AxiomCensus.lean` lists every theorem in the built environment with its axioms, and `check_axiom_profile.py --census` ([census](../../verification/lean/check_axiom_profile.py#L98 "census")) holds each to the same three, so a theorem the profile does not name is checked too; the census is a gate and is not hashed into the root. On success it prints the corpus root, the hash the kernel attestation binds to. The root covers the corpus sources, the toolchain and the axiom digest, and every source file under `verification/extraction` and `formal/`, build output aside, since the level-1 bindings rest on them; it hashes those two trees without building them ([proof-corpus-root.sh](../../verification/lean/proof-corpus-root.sh#L101 "extraction")), and the extraction gate below is what checks them. `python3 -m unittest test_check_axiom_profile`, run in `verification/lean`, tests the parser.

On 2026-12-19 the corpus has 198 modules and 1586 theorems (`verification/evidence/EVIDENCE.json`, `lean_specification`).

## 2. Rust to Lean extraction

This is the part that ties the Lean to the code that ships. Charon turns the source of the kernel itself (included by `#[path]`, never copied) into an intermediate form; Aeneas turns that into Lean; hand-written refinement theorems then say what the generated functions do.

With Nix, `nix develop .#proofs` is this toolchain already, pinned by hash (`tools/nix/proof-tools.nix`, [proof-tools.nix](../../tools/nix/proof-tools.nix#L17 "charonRust")): Charon with its nightly, Aeneas, and `lean`, `lake` and `leanc` picking the release the nearest `lean-toolchain` names, as elan does. Run the commands below in it and skip the install. Without Nix, install the toolchain once:

```sh
# Rust nightly with the compiler internals Charon reads
rustup toolchain install nightly-2026-06-01 --profile minimal \
  --component rustc-dev,llvm-tools-preview,rust-src

# Charon and Aeneas, prebuilt
mkdir -p "$HOME/exttools" && cd "$HOME/exttools"
curl -fsSL -o charon.tar.gz \
  https://github.com/AeneasVerif/charon/releases/download/nightly-2026.07.02/charon-linux-x86_64.tar.gz
tar xzf charon.tar.gz
curl -fsSL -o aeneas.tar.gz \
  https://github.com/AeneasVerif/aeneas/releases/download/nightly-2026.07.06-45061fa/aeneas-linux-x86_64.tar.gz
tar xzf aeneas.tar.gz
export PATH="$HOME/exttools:$HOME/.elan/bin:$PATH"
cd - >/dev/null
```

Then, from the repository root:

```sh
# 1. Regenerate every extracted crate and fail on any difference from the tree.
python3 tools/extraction/regen.py --repo-root .

# 2. The per-syscall rows of the capability-table refinement are current.
python3 tools/extraction/cap_table_rows.py --check

# 3. Build and check the refinement theorems.
cd verification/extraction/lean
lake exe cache get              # downloads the prebuilt mathlib
lake build 2>&1 | tee /tmp/extraction-build.log
cd ../../..

# 4. Every axiom the proofs rely on must be one the project states.
python3 tools/ratchets/stated_axioms.py --log /tmp/extraction-build.log --root .

# 5. The counts the tree is held to.
python3 tools/ratchets/proven_functions.py
```

What each step tells you:

1. `regen.py` regenerates the Lean from the kernel source and diffs it against the committed files. The last line it prints counts the crates and entry points of `crates.json`, 341 and 1040 in this tree ([crates.json](../../verification/extraction/crates.json#L3 "crates")). A difference means the kernel moved and the generated Lean was not refreshed; `--write` updates the files, `--only NAME` does one crate ([regen.py](../../tools/extraction/regen.py#L141 "--only"), [--write](../../tools/extraction/regen.py#L144 "--write")). `crates.json` in `verification/extraction` lists every crate and its entry points.
2. `cap_table_rows.py --check` ([cap_table_rows.py](../../tools/extraction/cap_table_rows.py#L194 "--check")) fails if the generated per-syscall rows of the capability-table refinement no longer match the extracted code, which happens when a syscall or a capability is added without rerunning it.
3. `lake build` is the proof check. A theorem that does not hold is an error here, and the build stops.
4. `stated_axioms.py` reads the axiom profile out of the build log and fails if a theorem uses an axiom that `verification/extraction/ASSUMPTIONS.md` does not state, or any `sorryAx`. The Aeneas standard library carries `sorry` in modules these proofs do not import; the check is what confirms none reaches a theorem here.
5. `proven_functions.py` prints the extracted-function count against a floor that may only rise: on 2026-12-20, 1040 extracted, 1040 named by a theorem, 0 without, 555 named in the statement of a theorem as well as its proof. The count matches names (`tools/ratchets/proven_classify.py`), not what a statement says (NKA-2026-034).

The pins, the scope and what extraction does not cover are in `verification/extraction/README.md`, `extraction-trusted-base-and.md` and `extraction-scope-honestly-stated.md` in that directory.

## 3. The evidence file

`verification/evidence/EVIDENCE.json` is a machine-readable inventory of all of the above: the counts, the pinned toolchains, the axiom policy. The `static-evidence` flake check regenerates it from the tree and fails if it differs from the committed copy ([`tools/nix/checks.nix:480`](../../tools/nix/checks.nix#L480 "static-evidence")). To check it yourself:

```sh
bash verification/evidence/collect-evidence.sh > /tmp/evidence.json
diff verification/evidence/EVIDENCE.json /tmp/evidence.json && echo same
```

It needs `jq`. The file is an inventory of what is there, not a proof by itself; the green runs above are the proof that it checks.
