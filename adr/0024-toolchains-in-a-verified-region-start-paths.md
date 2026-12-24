# ADR 0024, start paths: how a started program finds its own bundle

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024, record G4. Proposed; not built.

## The gap

A started program cannot name its bundle from its own path, which names
its store capsule
([table](0024-toolchains-in-a-verified-region-start-table.md#the-rule-of-the-rooted-gate)).
So clang finds neither its config, nor its resource headers, nor ld.lld;
CPython finds no standard library; the go tool finds no GOROOT
([`tools/nonos_toolchain_trees/README.md`](../tools/nonos_toolchain_trees/README.md#L26 "What a start must give")).
The start route hands a program `HOME` and what its starter gives, nothing
more.

## Decision: a defaults file in the bundle, read by the Terminal

1. **The file.** A bundle may hold `nonos/start/<row>` for each row of
   its own: plain ASCII, at most 4096 bytes and 32 lines, each ended by a
   newline, no blank line, each `arg WORD` or `env NAME=VALUE`, WORD and
   VALUE 1 or more printable bytes with no space, NAME by the rule of a
   variable name and on one line at most. `env HOME` and any name the
   Terminal sets for a start itself are refused. One parser,
   `parse_defaults` of `nonos_toolchain_bundle` beside `parse_starts`
   (S1), serves the seal and the Terminal.
2. **The seal holds it.** S2 refuses a bundle that holds `nonos/start/P`
   for a P that is no row of that bundle, or a file off the rule above,
   so one bundle at most holds the file of a row.
3. **The Terminal reads it.** Before a root start of row P, the Terminal
   lists `/toolchains` and reads `nonos/start/P` of the one bundle that
   holds it, if any, through vfs as any file it reads; vfs serves a bundle
   file only once the kernel checked its chunks against the baked root.
   The words of `arg` go after `argv[0]` and before the words of the
   person; each `env` goes into `env` unless the person exported that name
   or assigned it on the line, which wins. A file off the rule, or one
   held by two bundles, refuses the start with EINVAL before the call,
   never read in part.
4. **Children need none.** A driver hands the paths its child needs as
   arguments (clang gives ld.lld its inputs and `-o`, the go tool gives
   compile its flags), and a client passes the variables of its caller
   ([clients](0024-toolchains-in-a-verified-region-start-clients.md)), so
   `GOROOT` from the file of `go` reaches compile. Only the Terminal reads
   the file.
5. **What the trees lay.** `nonos_toolchain_trees` writes the files (S2),
   and each tree module names its rows in `ROWS`, the list its files are
   checked against:

   | Bundle | File | Lines |
   |---|---|---|
   | `llvm` | `nonos/start/cc` and `nonos/start/clang` | `arg --config=/toolchains/llvm/bin/x86_64-nonos-user.cfg`, `arg -resource-dir=/toolchains/llvm/lib/clang/21`, `arg --ld-path=/toolchains/llvm/bin/ld.lld` |
   | `python` | `nonos/start/python3` | `env PYTHONHOME=/toolchains/python` |
   | `go` | `nonos/start/go` | `env GOROOT=/toolchains/go` |
   | `rust` | none: it carries no program yet | |

## What it can do, hostile

The file feeds arguments and variables to a program the kernel still
starts under the ceiling, rooted, with its own bundle alone. A changed
file fails the chunk check; a file the seal packed can only make the start
of a program misbehave, as a changed program of a bundle could. The
Terminal parses it with bounds and no allocation past 4096 bytes. A word
in the form of a start header begins with a byte that is not printable
([`tool_argv.rs:40`](../src/userspace/tool_capsules/tool_argv.rs#L40 "tool_words")),
so the rule of the file holds none. The Terminal takes the file from
whichever bundle holds it, not from the bundle of the row, which it does
not know; S2 keeps the two the same on a release, and on a test set a
file in another bundle only feeds words to a start as a hostile file
could. A person who overrides `PYTHONHOME` or `GOROOT` breaks only the
run of that person.

## Why not the paths built into the images

- **CPython.** One build serves the `/usr` capsule and the bundle
  ([`mk/40-boot-disk.mk:133`](../mk/40-boot-disk.mk#L133 "/usr/lib/python314.zip")),
  configured with `--prefix=/usr`
  ([`build.sh:226`](../userland/nonos_cpython/build.sh#L226 "--prefix=/usr")):
  a built-in bundle prefix needs a second build of the interpreter.
- **Go.** The tools are built with `-trimpath`
  ([`build-tools.sh:61`](../userland/nonos_go/build-tools.sh#L61 "-trimpath")),
  so the image holds no path of the build; a GOROOT linked in would put
  one back, and the go-test runner hands `GOROOT` as the file does.
- **clang** could find its resource directory and ld.lld beside its
  config, by `<CFGDIR>` lines, and its config by a directory built in.
  Then the three toolchains would each find their bundle another way,
  each tested apart, where one file of one rule serves all three, and the
  rust programs when they come.

## Tests and planted reverts

| Unit | Test | What it proves | Planted revert it catches |
|---|---|---|---|
| S1 | `nonos_toolchain_bundle/tests/defaults.rs` | `parse_defaults` takes the files of the table above; refuses a blank line, a missing newline, a space in a word, an empty value, a name twice, `env HOME`, 33 lines, 4097 bytes | a name taken twice |
| S2 | `test_toolchain_starts.py` in `tools/nonos_dev_image_tests/`, new with S2 | the seal refuses a file of a row of another bundle, a line off the rule, a file past 4096 bytes | the row of the file not looked up |
| S2 | `tools/nonos_dev_image_tests/test_toolchain_trees.py`, more | each tree of the table above holds its files, each a row of its `ROWS`, and each parses | a file laid for a row the module does not name |
| S9 | `terminal_line_proofs/src/shell/toolchain_defaults_tests.rs` | the words of `arg` after `argv[0]` and before those of the person | the defaults put after the words of the person |
| S9 | same file | an exported variable and an assignment on the line win over `env` | the file read after the exports |
| S9 | same file | a file off the rule, or one in two bundles, refuses the start before the call | the first bundle that holds the file taken |
| S10 | the booted run of the tests page | `cc hello.c -o hello` typed in a home directory builds `hello`, which prints its line | the defaults file not read |
