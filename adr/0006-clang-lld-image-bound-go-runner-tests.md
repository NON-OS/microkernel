# ADR 0006, extended: the go runner, its tests, reverts and open items

Part of the [go runner](0006-clang-lld-image-bound-go-runner.md) page, unit
G4 of the [go run](0006-clang-lld-image-bound-go-run.md) page. Every test
below ran on the build machine; none is a booted run.

## Tests

| Test | What it proves |
|---|---|
| `kernel_proofs`, plain and with `nonos-dev-attest`: `named_arm_tests`, `named_site_tests`, `named_rule_tests`, `named_root_tests`, `named_only_tests` | the named bit reaches its arm before any other refusal; a release kernel answers EPERM unread; the development arm gates before it reads, reads the name and the root once each, keeps the rule order, holds the arguments, the root and the name after step 1, reads the tree again and refuses EPERM unless it is the one of the gate, bounds the name and the root copied before the hold together, and starts from the pack; the caller read from the process table; only that arm asks the rule; the route granted on a development kernel alone; the tool form EPERM, with one line, to a caller of a tree with a pack and to no other, asked by the tool arm before step 1 from the packs of the kernel, never by the named arm, which still starts that pack |
| `tool_line_tests`, `tool_child_glue_tests`, `tool_grant_glue_tests` | `image=<name>` before the root, which stays last; the tool form names no image |
| `go test cmd/go/internal/nonosrun`, run by `build.sh` after `make.bash` | each refusal and its errno, the order EPERM, E2BIG, EINVAL, the flag spellings, `-p` added and bounded, the whole fixed environment, `CC`, `CXX`, `FC`, `AR`, `PKG_CONFIG` below `NoTool` and `GOAUTH=off`; `go env` with no key or a key that asks the C compiler EPERM, and a root that holds `NoTool`; a total of names cut short, or one that errs, is no count and E2BIG; `-compiler` other than `gc`, `-ldflags` asking for the external linker and a response file in `-asmflags`, `-gcflags` or `-ldflags` EPERM, in every spelling, before E2BIG and EINVAL; an argument or a value of each flag that can reach a tool (`-installsuffix`, `-pkgdir`, `-pgo`, `-coverpkg`, `-covermode`, `-overlay`, `-o`, `-modfile`, `-tags`, `-buildmode`, `-trimpath`, `-C`) that starts with `@` EPERM; `TMPDIR` below the build root |
| `go test cmd/internal/objabi` and `-run Nonos cmd/link/internal/ld`, patch 0024 | a tool on nonos expands the response file go writes once and refuses every other; the linker on nonos refuses external linking and every start of a host linker or archiver |
| the tests of patch 0024 in `syscall`, under the probe rooted at a run | which paths name a tool image; the root of a child is the last `NONOS_FILE_ROOT`, made absolute, else the working directory; a fifth child is EAGAIN unasked and a fourth is asked; once `NamedStartsOnly` is asked, a path that is no tool is EPERM, rooted or not, a tool is EPERM unrooted and still asked rooted; a total of a tree is its files and directories, and a reply that says its walk stopped short is E2BIG |
| `std_pal_proofs`: `refusal_tests` | every errno the call answers, the named and the tool arms included, has a line of its own in std, ENOENT among them |
| `tools/nonos_go_probe`: `test_tool_spawn`, `test_pack_tree`, `test_roots`, `test_dirstat` | the probe answers each form in its kernel order (the tool form: word, start rule, a tree with a pack, step 1; the named form: start rule, word, rule, step 1) on a normal run, `MkFileRoot`, holds a rooted process to its root in the file service, and gives the total of a tree as the service does, stopping at its bound of 20000 names and saying so |
| `userland/nonos_go/test/probe.sh` | the go tool as go-test: `go version`; `go env` with a hostile start environment prints the fixed one, `CC` below `NoTool` though `go.env` names an ELF of the run; a build whose `go.env` names that ELF as `GOCACHEPROG` ends EPERM with no tool form start; `go env` with no key refused; `go run`, `-toolexec`, `-ldflags=-linkmode=external`, `-ldflags=all=@link.rsp`, `-installsuffix @link.rsp`, an unrooted start, `-mod=mod` and a run over 2048 names refused with their errnos; `link.elf -installsuffix @file` ends unread; a build with no `link` image ends ENOENT at its named start; the build links through the response file go writes; the build starts compile, asm and link by name, each `image=<name>` rooted at `<run>/child/build`, and `hello.elf`, rooted at `<run>/child/run.0`, prints `go-build.expected` |
| `userland/nonos_go/test/go-test.steps`, checked by `tools/nonos_drive/test_steps_files.py` | the booted steps, the prefix of `cc-test.steps`, then `go-test build` |

## Reverts caught, each planted alone

- Kernel: the route granted on a release kernel; the name read before the
  gate; the gate dropped; the image taken from user memory; the hold
  before step 1; the caller read as rooted; the tree read off the path
  of the run; the named bit read after the tool form; the image field
  dropped or printed after the root; the name dropped at the child; the
  arguments held alone, or without the name; the arguments read before
  the hold; the tree not read again, its check off, or answered EINVAL;
  the bound before the hold on the root alone; `UNHELD_MAX` without the
  name; the pack tree rule removed from the tool arm, asked after step 1,
  with no line, over no packs, on any tree, or on any tree once a pack
  exists; the rule asked on the named arm, or beside `admits` in its gate.
- std: the ENOENT line dropped; the named arm left out of the call.
- Runner: `run` admitted; the allow list dropped; `-toolexec` admitted; a
  flag with two dashes unread; `=value` not cut; an unrooted process
  admitted; the names bound one past; a total cut short counted; names
  not counted whole admitted; EINVAL before E2BIG; `-mod=mod`
  admitted; `-mod` not required; `-p` unbounded; `-p 2` not added;
  `CGO_ENABLED=1`; `-buildvcs=false` or `GOPROXY=off` dropped; `HOME`
  outside the run; `NONOS_FILE_ROOT` at the run, not its build root;
  the hand off check dropped or after E2BIG; `-compiler` admitted;
  `-extld` or `-extldflags` admitted; `-linkmode=external` admitted; `=`,
  quotes, two dashes or a value in its own argument unread; a response
  file admitted; `-gcflags`, `-asmflags` or `-ldflags` unread for one; a
  word that starts with `@` unread; an `@` lead admitted, in a value
  after `=`, in the next argument, single or double quoted.
- Tools: the link mode unchecked; the host linker or the archiver started;
  an external link admitted; the host read as another; a response file
  taken past the sole argument, from another directory, of another name,
  or with `@` inside; the rule off on nonos; Flagparse around it; the
  file of go refused (probe.sh fails at the build).
- Library, the named starts: the check dropped, after the root is read,
  or refusing a tool too; an unrooted start under the hold signed; the hold never set; the runner not asking it
  (probe.sh fails at the `go.env` build).
- Runner, the C toolchain: `go env` that asks it admitted, asked of
  every subcommand, or after E2BIG; `go env` with no key admitted; a flag
  counted as a key; `GOGCCFLAGS`, `PKG_CONFIG` or a `CGO_` flag key
  admitted; `=value` not cut; a root that holds `NoTool` admitted, read
  untrimmed, or matched by prefix; `CC`, `CXX`, `FC`, `AR`, `PKG_CONFIG`
  or `GOAUTH` dropped; `CC` empty; `NoTool` below the run.
- Library: any directory taken as a tool directory; the tool directory
  matched short of a whole component; `.` and `..` taken as names; the
  first `NONOS_FILE_ROOT` taken, or an empty one; a fifth child asked; a
  total that stopped short read as a count; directories left out of a
  total; a path past 255 bytes asked.
- Probe: the tool form root read before step 1; the tool form start rule
  before its word; the run compared unnormal; step 1 skipped on the
  named form; the root of step 1 before its caps; the root check dropped; ENOENT before EINVAL; an unrooted caller,
  caps past the ceiling or a fifth child admitted; a rooted caller given
  the signed form; the root of another process read; the file service
  root dropped, a sibling taken by prefix, or a rename out of the root;
  a total unbounded, its stop hidden, its directories left out, or not
  answered; the runner start leaving the names uncounted; the pack tree
  rule dropped, before the word, after step 1, or on the named form.

## Open

- **The run of C6.** `go-test build` as the go run page sets it (unpack the
  pruned sources and the module, `go version`, `go build`, start
  `hello.elf`, print its lines) is not built: the runner admits `build`
  only with `-mod`, so on a booted image the steps of `go-test.steps` end
  EINVAL today. The pack go-test would unpack (C5) is not built either.
- **The bound of names.** The runner counts the names below the root by
  the total the file service gives of the tree, not by listings, which
  leave out the names past one 64 KiB reply; a total that stopped short
  is refused E2BIG. The count is taken once, at the start of the run; the
  names go-test itself creates after it stay bounded by `NAMES_PER_OWNER`
  ([`budget.rs:40`](../userland/capsule_vfs/src/store/fdtable/budget.rs#L40 "NAMES_PER_OWNER")),
  2048.
- **C4.** The measurement of a pack image is printed but not yet checked
  against one fixed when the kernel is built.
- **Siblings below `<run>/child/`** are kept apart by the runner, not the
  kernel: compile, asm and link share `child/build` by C2.
- **The start of `hello.elf` (C6).** The kernel refuses go-test the tool
  form, so C6 needs a relaxation: the tool form from a pack tree admitted
  for a root under `<run>/child/run.` alone
  ([starts](0006-clang-lld-image-bound-go-runner-starts.md)).
- **No booted run.** The kernel arm compiles with `nonos-capsule-go-test`
  over stand-in pack files; no image carrying the pack was booted.
