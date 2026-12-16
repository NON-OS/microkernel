# Runtime suites booted on NONOS, 2026-12-15

The upstream test suites of seven language runtimes, run on one booted
development image and held against the Linux reference each runner keeps.
This is a measurement, not a gate: no row of
[applications, runtimes, installation](os-apps.md) changes status on it.

> [!IMPORTANT]
> Lua and Perl give the same counts as their Linux reference. OCaml reaches
> the last case over four boots, with 2 failures and 3 hung cases that Linux
> passes; Erlang runs to the end with 57 failures against 37 on Linux. Ruby,
> Zig and PHP do not finish a run yet. Go is in [O-R4](os-apps.md#runtimes-and-compilers).
> A [second image](#a-second-image-2026-12-15) on later `main` repeats the Lua and
> Perl counts and fails seven OCaml `parallel` cases.

## The image

| Item | Value |
|---|---|
| Commit | `396bb3a06b2e11a00992689ff26829f01145ea8b`, on `main`, tree `7a602e57fce8606d8757dd68e3083ed4fe7af5c3` |
| Built with | `tools/nonos-dev-image --profile dev`, with `--with-feature` for `nonos-capsule-lua-test`, `-perl-test`, `-php-test`, `-ocaml-test`, `-erlang-test`, `-ruby-test`, `-zig-test`, `-zig-std` and `-go-std` |
| Image | sha256 `63af4ca1e1730ab4b6415790f98505f92c00ede04f3d4f6e32006750eb7c4bb4` |
| Machine | QEMU with KVM, 8 cores, 8 GB, 1920x1080 |
| How | each runner typed in the Terminal, and `<runner> resume` after every `BATCH` line |

## Results

| Suite | NONOS | Linux reference | Notes |
|---|---|---|---|
| Lua 5.5.1, `lua-test` | total 30, pass 27, fail 1, skip 2 | the same | `literals.lua:300` fails on Linux too, on musl ([`capsule_lua_test`](../../../userland/capsule_lua_test/README.md)) |
| Perl, `perl-test` | total 202, pass 177, fail 0, skip 25 | the same ([`perl-test.expected`](../../../userland/nonos_perl/test/perl-test.expected)) | |
| OCaml, `ocaml-test` | 411 cases: pass 280, fail 2, 3 hung, skip 126 | pass 285, skip 126 ([`ocaml-test.expected`](../../../userland/nonos_ocaml/test/ocaml-test.expected)) | fail: `parallel/domain_id.ml`, `weak-ephe-final/weaktest_par_load.ml`; hung over 7 minutes: `lib-systhreads/testpreempt.ml`, `parallel/join.ml`, `weak-ephe-final/weaklifetime.ml`; four boots, resumed with `ocaml-test 207`, `244` and `283` |
| Erlang, `erlang-test` | total 4250, pass 2178, fail 57, skip 2015 | pass 2197, fail 37, skip 2016 ([`erlang-test.expected`](../../../userland/nonos_erlang/test/erlang-test.expected)) | the first booted run; most failures in `tar_SUITE` 12, `filelib_SUITE` 11, `y2k_SUITE` 7, `nif_SUITE` 5 |
| Ruby, `ruby-test` | to case 149: pass 97, fail 26, crash 20, skip 6 | not written yet ([`capsule_ruby_test`](../../../userland/capsule_ruby_test/README.md)) | no `SUMMARY`; see Limits |
| Zig, `zig-std` | cases 0 to 314: all pass but the two that hung | total 3406, pass 3374, skip 32 ([`capsule_zig_std`](../../../userland/capsule_zig_std/README.md)) | hung at `Thread.test.setName,_getName` (209) and `heap.SafeAllocator fuzz_multi_threaded` (314); the run from case 315 on is not finished |
| PHP, `php-test` | does not start | total 7120, pass 6840, skip 280 ([`php-test.expected`](../../../userland/nonos_php/test/php-test.expected)) | `could not write the suite under /tmp/php-test: No space left on device`, at 8 GB and at 16 GB of memory |

## A second image, 2026-12-15

Built the same way from `41c85c4800665f699af5eafc665e8fb5a1f4dc99` on `main`
(tree `b9e2e2d0ef5fd0b4c720989c29f08cb59aacda67`),
image sha256 `d79f41439d8cef092604bfbe6f1d6f019b3c979a1f3e595b33c76bd07f317c8e`.

| Suite | NONOS | Against the first image |
|---|---|---|
| Lua, `lua-test` | total 30, pass 27, fail 1, skip 2 | the same |
| Perl, `perl-test` | total 202, pass 177, fail 0, skip 25 | the same |
| OCaml, `ocaml-test 207` | seven cases fail at once with exit 2: `parallel/domain_dls.ml`, `domain_dls2.ml`, `domain_id.ml`, `join.ml`, `prodcons_domains.ml`, `tak.ml`, `test_issue_11094.ml`; `weaklifetime.ml` does not hang | worse: on the first image only `domain_id.ml` failed and `join.ml` hung; the cause is not known |
| Erlang, `erlang-test` | no `SUMMARY`: the run stopped after 10 of its 11 `BATCH` lines were resumed | not comparable |

## Limits

- One machine, and one run of each suite per image. The OCaml figures of the
  first image add up four boots, so there is no one `SUMMARY` line for it.
- Ruby: the log has 21 `Segmentation fault` lines in `bootstraptest` cases,
  the first at `test_autoload.rb@25`; past case 149 the interpreter writes
  no more records, not even the `TIMEOUT` record its runner writes for a
  case past 180 s
  ([`capsule_ruby_test`](../../../userland/capsule_ruby_test/README.md)).
  The first fault, likely in a thread of `ruby-test`, is a user write to a present
  page without the user bit, which is how a `PROT_NONE` page is mapped
  ([`src/syscall/microkernel/memory/mmap.rs:50`](../../../src/syscall/microkernel/memory/mmap.rs#L50 "PROT_NONE")),
  one stack slot below the stack pointer. The cause is in the C library: a
  detached thread, as every Ruby thread is, unmapped its own stack and then
  made a call that pushed onto it, where the next thread stack may already
  be mapped
  ([`__unmapself.s`](../../../userland/nonos_musl/overlay/src/thread/x86_64/__unmapself.s "__unmapself")).
  The exit now finds the wake count before the unmap and uses only
  registers after it. Not yet confirmed by a booted run.
- Erlang: the emulator does not exit after a `BATCH` line; Ctrl+C, then
  `erlang-test resume`, goes on.
- The screen locks after 5 idle minutes by default and takes the keys typed
  after that. Set Settings, Security, `Auto-lock after idle` to 0 before a
  long run.
- Not run yet in this measurement: `go-std`, `zig-test`, and clang and
  rustc on NONOS (`cc-test`, `rustc-test`).

## Check it yourself

Build the image as above, boot it, and type a runner name in the Terminal.
Each runner README gives the steps file `tools/nonos-drive` replays and the
`nonos_libc_compare` line that holds the NONOS verdicts against the Linux
ones by name, for example
[`capsule_erlang_test`](../../../userland/capsule_erlang_test/README.md):

```
python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite erlang
```

## See also

- [Applications, runtimes, installation](os-apps.md)
- [Section B screenshots](../../media/shots/apps.md)
