# tools

The host-side programs that build, seal, boot, measure and check NONOS. None
of them runs on a NONOS machine; each runs on the build host or a CI runner
from the root of the checkout.

## What is here

- `nonos-*` (87 entries): one command each, run by path, for example
  `tools/nonos-records`, `tools/nonos-image-twice`, `tools/nonos-dev-image`.
  Each prints its own usage with `--help` and says what it does in its
  first docstring or comment.
- `nonos_*` (41 Python packages): the code behind those commands, one
  package per command or family (`nonos_seal` behind the seal,
  `nonos_records` behind `nonos-records`, `nonos_qemu` behind `nonos-qemu`).
  Their tests sit beside them as `test_*.py`.
- `nix/`: the build helpers of the flake, among them `inputs.py`, which keeps
  `tools/nix/inputs.json` in step with the tree.
- `doc_audit/`: the documentation and module size report that
  `nonos-ci/local-checks.sh` prints.
- `extraction/`: the checks of the formal extraction, among them `holes.py`,
  which lists what the extraction cannot yet support.
- `proofs/mounted_by.py`: names the proof crates that mount a given source
  file by `#[path]` or `include!`.
- The rest are single scripts or small packages named for their job:
  `build-budget.py`, `boot-time.sh`, `system_map_*.py` and the like.

Release keys are made only by the release signer, outside this repository.
`tools/nonos-dev-image` makes throwaway development keys, and
only inside its copy of the checkout under `target/dev/tree`.

## Build and test

Nothing here is built ahead of use: the Python tools run with Python 3 (the
signing and policy tools also need the `cryptography` package), and the Rust
ones are built by the flake or by `cargo` inside their own directory. The
tests run with pytest:

```
python3 -m pytest -q tools/<package>
```

## Figures

Wall time of `python3 -m pytest -q -p no:cacheprovider tools/<package>` on
a 4-core cloud container at fa813933f3:

| Package | Tests | Time |
|---|---:|---:|
| `doc_audit` | 14 | 0.3 s |
| `nonos_records` | 15 | 0.6 s |
| `nonos_release_tests` | 10 | 0.3 s |
| `nonos_qemu` | 73, 8 subtests | 0.5 s |
| `nonos_drive` | 61, 1 458 subtests | 31 s |
| `nonos_proofs_affected` | 3 | 0.3 s |

`python3 -m pytest tools` as a whole did not finish in 900 s on that
container: some suites build or boot an image, so run the package a change
touches rather than the whole tree.

## License

AGPL-3.0, like the rest of NONOS.
