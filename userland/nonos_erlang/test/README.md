# nonos_erlang tests: the OTP cases erlang-test runs

`../suite/cases.txt` names the cases of the OTP test suites that
`erlang-test` runs, `run NAME` a line, and those it leaves out, `skip
NAME: REASON`; NAME is `SUITE/CASE`, or `SUITE/GROUP/.../CASE` for a case
inside groups. `../suite/stage.sh` lists every case of the suites with
`../suite/erlang_test_list.erl` and writes the list again with `python3 -m
nonos_erlang.select` (`tools/nonos_erlang/select.py`), and the stage is
refused when the committed list is not that one. This page is for someone
changing what `erlang-test` runs or reading why a case is left out.

The directories: `lib/stdlib/test` (the standard library) and
`erts/emulator/test` (the emulator). Of their 4250 cases, 2244 run and
2006 are left out:

| Directory | Suites | Run | Left out |
|---|---|---|---|
| `lib/stdlib/test` | 86 | 1641 | 756 |
| `erts/emulator/test` | 103 | 603 | 1250 |

Eleven suites are not listed at all (`../suite/left_out.txt`, which names
a suite without its `_SUITE`): four whose data directories would take the
program past the 16 MiB the kernel loads (`unicode_util_SUITE`,
`shell_docs_SUITE`, `big_SUITE`, `bs_utf_SUITE`), two benchmarks, which
give no verdict (`stdlib_bench_SUITE`, `estone_SUITE`), `jit_SUITE`, with
no JIT to test, `lttng_SUITE`, `win32reg_SUITE` and `zzz_SUITE`, which
test what this emulator is built without or look for core files, and the
suite of trace sessions of the emulator, whose full name has the form of a
session id, which the public text of NONOS does not carry (its 20 cases,
18 of which pass in the reference).

`lib/kernel/test` is not listed: of its 1613 cases most start a peer
node, use the network or start a port program, and four of its suites
(`bif_SUITE`, `code_SUITE`, `multi_load_SUITE`, `zzz_SUITE`) have the names
of suites of `erts/emulator/test`, which one code path cannot hold both
of. No ExUnit case runs here; the tests of Elixir are `elixir-test`
(`../../nonos_elixir/README.md`).

A case is left out when a function it reaches by name, through the
functions of its suite and its init and end functions, meets the first of
these, in this order:

- it ends or restarts the emulator the runner is in (8: `erlang:halt`,
  `init:stop`, `init:restart`, `init:reboot`);
- it starts or reaches another node (1172: `peer`, `net_kernel`, `rpc`,
  `erpc`, `global`, the node forms of `spawn`, `spawn_link`, `spawn_opt`,
  `monitor_node` and the like, even when the node is the local one);
- it starts a program or a port (169: `os:cmd`, `open_port`, the
  host-name port of `inet_gethost_native`);
- it uses the network (1: `gen_tcp`, `gen_udp`, `socket` and the like);
- it loads a shared object (174: `erl_ddll`, `erlang:load_nif`);
- it calls a function of `ct` or `test_server` that the runner does not
  give (5, `tools/nonos_erlang/given.py`), or a module erlang-test does not
  carry (477: `ct_property_test` for 330 of them, as no property testing
  tool is carried; then modules a suite compiles at run time from its data
  directory, `os_mon`, `cover`, `dbg`, `crypto`, `syntax_tools`).

A call made through `apply` or a variable module is not seen by the
listing: such a case runs, and fails if the call fails.

`erlang-test.expected` is the Linux reference of the whole list: the
runner and the cases linked in the Erlang that `../host.sh` builds of the
same release over the stock musl, clang and the compiler-rt builtins
NONOS_RT names, run on the build machine (`../suite/host.sh`), in 8
batches: `SUMMARY total 4250 pass 2197 fail 37 crash 0 timeout 0 skip
2016`. It is that build on Linux, not the Erlang/OTP of a Linux
distribution. The 10 skips past the 2006 of the list are skips the cases
give themselves (lock counting not built, a 32-bit machine, a file name
encoding other than UTF-8). The 37 cases that fail there fail the same way
on each run. Four are half precision floats in binaries
(`bs_construct_SUITE/coerce_to_float` and `fp16`,
`bs_match_misc_SUITE/t_float` and `fp16`), a defect of the builtins
archive and not of Linux, now fixed: configure finds `_Float16`
convertible on x86_64, so the emulator converts through `__extendhfsf2`
and `__truncdfhf2`, and the archive NONOS_RT named took and gave the half
float in a general register while clang passes it in `%xmm0`. The archive
is now made by `tools/nonos_builtins/build.sh` with
`-DCOMPILER_RT_HAS_FLOAT16`, as the CMakeLists of compiler-rt builds it,
and `tools/nonos_builtins/test_half.py` probes it. The reference above
was run against the archive of before; after the Erlang of `../host.sh`
is built again against the new one, these four are expected to pass and
the reference to read pass 2201 fail 33. `nonos-cc` links the same archive
(`../../nonos_musl/nonos-cc.in:28`), so the same holds for the NONOS
emulator once it is built again. Then seven of `y2k_SUITE`, cases that read the debug
information or documentation the stage strips or a source file it does
not carry (`edlin_expand_SUITE`, `module_info_SUITE`, `filelib_SUITE`,
`erl_lint_SUITE`), five of `nif_SUITE` that reach a NIF through a call
the listing does not see, and single cases of other suites. A NONOS run
is compared with it by name (`nonos_libc_compare --suite erlang`). `refused.expected` holds what
`refused.erl` prints there with `fork` and `vfork` answered ENOSYS.
