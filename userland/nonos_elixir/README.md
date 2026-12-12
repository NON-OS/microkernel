# nonos_elixir: Elixir on the BEAM of NONOS

Elixir 1.20.5, the newest release built for OTP 28, run by the Erlang/OTP
28.5 BEAM emulator of `userland/nonos_erlang`. Elixir is beam files and
no C: its source is compiled on the build machine by the Erlang of
`userland/nonos_erlang/host.sh`, and the beam files run unchanged on the
emulator built for NONOS. Nothing here runs under the Linux personality.
This page is for someone building Elixir for NONOS, changing what
`elixir-test` runs or reading what it prints.

## The source

`tools/nonos_elixir/pins.py` pins `elixir-1.20.5.tar.gz` by its sha256
([`pins.py:35`](../../tools/nonos_elixir/pins.py#L35 "SHA256")) and names
two places for it
([`pins.py:31`](../../tools/nonos_elixir/pins.py#L31 "URLS")): the
distfiles mirror of Gentoo, then the archive of the tag
`v1.20.5` on github.com. The release publishes no checksum of the
archive of its tag, so the pin was checked from the tag itself: the tree
of the tag, fetched by git, written by `git archive` under the prefix
`elixir-1.20.5/`, is the mirror tarball byte for byte once ungzipped, and
`gzip -n` of it gives the pinned sha256 again. `python3 -m nonos_elixir
OUT --cache DIR` (run in `tools/`) tries each place in turn, stops at a
sha256 that is not the pinned one, and unpacks the files and directories
under `elixir-1.20.5`, refusing a link, a path that leaves the tree, or a
`VERSION` that is not the pinned one (`tools/nonos_elixir/source.py`).
The Nix build fetches the same pin (`tools/nix/beam-test.nix`).

## Building

```
userland/nonos_erlang/host.sh target/erlang-host
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_erlang/build.sh target/elixir/erlang
userland/nonos_elixir/suite/build.sh target/elixir
```

`build.sh` runs `make compile` of the release with the `erl`, `erlc` and
`escript` of the host Erlang in `PATH`
([`build.sh:43`](build.sh#L43 "make compile")). Two things the host
Erlang has not are given first: the parser generator, compiled from
`lib/parsetools` of the OTP source into `OUT/yecc`
([`build.sh:38`](build.sh#L38 "erlc")), and `generate_app.escript`,
whose `#!` line names `/usr/bin/env`, copied with a `#!` line naming the
host `escript` ([`build.sh:41`](build.sh#L41 "generate_app")). A stamp of
the source, the script and the host Erlang
([`build.sh:32`](build.sh#L32 "STAMP")) lets a second run do nothing.

`suite/build.sh` stages the beam files of Elixir and ExUnit, the boot
file and the libraries of `userland/nonos_erlang`, the test files and
the runner (`suite/stage.sh`), packs them into the C program
`elixir-test` with the emulator built for NONOS, links it with
`nonos-cc`, and refuses a program over the 16 MiB the kernel loads
([`suite/build.sh:57`](suite/build.sh#L57 "16 MiB")), the bound of
[`bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX").
The beam files are stripped by `beam_lib`: the Elixir ones keep `Attr`,
`CInf`, `Docs` and `ExCk`, which the tests read, and the protocols also
keep `Dbgi`, which `Protocol.consolidate` reads
([`stage.sh:61`](suite/stage.sh#L61 "Dbgi")). The last build was 11.4
MiB, 7.1 MiB of it carried files.

## Why a capsule of its own

`erlang-test` carries the OTP suites and is 13.3 MiB already; Elixir,
ExUnit and the test files of Elixir would take it past 16 MiB. So
`elixir-test` is its own development capsule
(`userland/capsule_elixir_test`), sharing the emulator, the libraries
and the output sink of `erlang-test`, but no files.

## What runs

`suite/files.txt` names each test file of `lib/elixir/test/elixir`:
`run FILE`, `part FILE LINE: WHY` for one test of it left out, and `skip
FILE: WHY`. `python3 -m nonos_elixir.select` writes it, reading each file
for what NONOS does not do here
([`select.py:35`](../../tools/nonos_elixir/select.py#L35 "REASONS")):
ending the emulator, another node, starting a program or a port, the
network, a shared object. A call inside a test
([`select.py:46`](../../tools/nonos_elixir/select.py#L46 "TEST")) leaves
out that test, one outside every test the whole file; `stage.sh` refuses
a stage whose list is not the committed one
([`stage.sh:37`](suite/stage.sh#L37 "cmp -s")). Of the 117 files, 116 run
and `kernel/cli_test.exs` is skipped; 23 tests are left out, 20 of them in
`system_test.exs`.

The runner, `suite/elixir_test.ex`, runs one file at a time, as `mix
test` would with `--seed 0`: the `test_helper.exs` of the release, then
the file, then `ExUnit.run` with the exclusions of the helper and a
location filter per left out test
([`one_file.ex:73`](suite/one_file.ex#L73 "location")), in a process whose
output goes nowhere. It prints one record per file: `PASS FILE (T tests,
E excluded, S skipped)`, `FAIL FILE (F of T tests failed: NAMES)` or
`FAIL FILE (the file does not compile: WHY)`, `TIMEOUT FILE (WHY)` past
180 s or `ELIXIR_TEST_LIMIT` seconds, which ends the run with status 1
([`one_file.ex:19`](suite/one_file.ex#L19 "@limit")), `SKIP FILE: WHY`,
`CRASH FILE` for one that ended the emulator, `BATCH` where a batch of about 240 s stops
([`elixir_test.ex:21`](suite/elixir_test.ex#L21 "@batch_seconds")), and `SUMMARY total 117 pass P fail F crash C timeout T
skip S`. `elixir-test resume` goes on from the place file
([`place.ex:53`](suite/place.ex#L53 "resume")); `elixir-test N` starts at file N.

`suite/check.sh` runs the runner on `suite/fixture` eight ways, with a
limit of 10 s a file, one of whose files sleeps past it, and compares the
records with `suite/fixture/records.expected`.

## The Linux reference

`suite/host.sh` runs the same runner, on the same stage, by the host
Erlang. Three runs gave the same records, `test/elixir-test.expected`:
`SUMMARY total 117 pass 108 fail 8 crash 0 timeout 0 skip 1`. The 108
files that pass ran 6655 tests; the 8 that fail ran 773, of which 29 fail:

| File | Why it fails |
|---|---|
| `exception_test.exs` | blame reads the `Dbgi` of Elixir, stripped to stay under 16 MiB |
| `file_test.exs` | a directory with no access is readable when run as root |
| `kernel/dialyzer_test.exs` | dialyzer is not built (`userland/nonos_erlang/apps.txt`) |
| `module/types/expr_test.exs` | two tests call `:crypto`, not built |
| `module/types/integration_test.exs` | built-in protocols of `iex` and `mix`, not carried |
| `record_test.exs` | `public_key.hrl`, not built |
| `string_test.exs` | three randomized tests call `:crypto.strong_rand_bytes` |
| `system_test.exs` | `find_executable/1` finds no `erl` in `PATH` |

`test/elixir-test.steps` drives the booted run with `tools/nonos-drive`;
`python3 -m nonos_libc_compare EXPECTED SERIAL_LOG --suite elixir` (in
`tools/`) holds its verdicts against these by file.
