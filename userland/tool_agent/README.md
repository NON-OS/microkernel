# tool_agent: `agent` in the Terminal

`agent "<goal>"` plans, writes and tests Python for a goal, on the machine,
with no network. `agent` alone says how ([words.rs](src/words.rs#L25 "USAGE")).

1. The coder is the largest model engine.tide holds in memory, tried from
   coder-32b down to coder-1.5b; one it would stream from the drive reads
   the whole model for every token, so it is used only when none is held, or
   when `--model` names it ([models.rs](src/models.rs#L80 "choose")). Each tier tried is
   printed with what came of it, and each opened and not used is closed.
2. The planner splits the goal into one or two tasks, each a file and the
   sealed test that proves it, and the tests are shown whole
   ([drive.rs](src/drive.rs#L105 "plan_of")).
3. Nothing is written until the person types yes; then each sealed test runs
   in the box before any code and must fail there, or it proves nothing and
   the task ends refused ([drive.rs](src/drive.rs#L99 "is_yes")).
4. The coder writes each file; with two tasks, both answers come from
   sessions open at the same time, in the same waves of engine.tide
   (agent_run `Tide::ask_together`). A task that uses the file of the
   other (`USES`) waits until that file ships: its test runs before any
   code only then, and it ends unshipped when that file is not shipped. The tester runs the sealed test in the
   Linux box, the reviewer reads a version that passed, and a failure goes
   back to the coder with what the test said, up to four tries. An
   objection of the reviewer must name a call and the value it should give,
   which is run in a box of its own against the file, or a line that reads
   or writes outside the file; one the box contradicts, or that names
   neither, is not held, and the run says so. A coder
   that hands back, byte for byte, the file the reviewer rejected stops
   trying: the person sees the file, that the sealed test passed and the
   words of the reviewer, and types yes to ship it as it is; anything else,
   or the end of input, ends the task unshipped. The log records the
   decision of the person ([drive.rs](src/drive.rs#L331 "decide")). A call
   the file answers with another value than the reviewer expects, of a file
   the sealed test passed, is asked of the person: they see the call, what
   the file gives and what the reviewer expects, and type yes if the value
   of the file is right, and it ships; anything else holds the reviewer
   right, and the coder tries again; the end of input, nobody to ask, ends
   the task unshipped ([drive.rs](src/drive.rs#L356 "ask_value")).
5. Each step is printed as it happens: who works, the words of the model as
   they come, each diff, each test run with its output, each retry and its
   reason, and the file shipped ([print.rs](src/print.rs#L28 "Printer")).

The model is closed when the run ends. The files go in `/home/agent/<run>/`. The event log of each task is kept whole
in `/home/.city/<id>.nevl` after each step, where the City lists its recordings.

## The box

Each try starts `linux --box strict python3 -` through MkToolRun of
`tool.linux.box` and hands it one script on its input
([script.rs](src/script.rs#L57 "driver")). The script lays the file and the
sealed test in `/tmp/agent`, runs the test with unittest in a child process,
prints what the child printed with `| ` before each line, and ends with one
verdict line that starts with a word drawn for the try. The digest in that
line is the one of the sealed test as it stood after the run; a run whose
digest is not the approved one is refused. The box is held to two minutes and
256 KiB of output ([boxed.rs](src/boxed.rs#L43 "LIMITS")); only one box runs at a time.

## Languages

`agent --lang rust|c "<goal>"` writes Rust or C in place of Python, on the
same rules: a sealed test per file, approved before any code, failing before
any code, then passing, read by the reviewer, whose objection must be one the
box can run, in the language of the file ([lang.rs](../agent_run/src/lang.rs),
[objection.rs](../agent_run/src/objection.rs)). The box is the same strict box
in the image of the toolchain, `linux --box strict --in rust sh -s`,
`--in gcc` or `--in go`, and the script is one the BusyBox `sh` every image has runs: it
lays the files, builds the test (`rustc --test`, `gcc` with the test and
the file, or `go test -c`), runs it, counts `test ... ok` and `FAILED`
lines, `ok` and `not ok` lines, or `--- PASS` and `--- FAIL` lines, and prints the verdict line as the Python script does
([script.rs](src/script.rs#L302 "driver_sh")). A build that fails is a failed
try, and the coder is told what the compiler said. A goal of a library and a program
that uses it (`TASK main.rs USES calc.rs`, or main.c) builds the program as
`./prog` with the library laid beside it, read-only, and then its test,
which runs `./prog` with arguments and holds what it prints
([script.rs](src/script.rs#L224 "build_for")). The image must be
installed from the stick; a box that finds no image says so.

| Language | Box | Built by | Peak memory, host | Build, host | In `/tmp` | Fits the strict box |
|---|---|---|---|---|---|---|
| Python | python3 | none | | | the files | yes |
| C | gcc image | `gcc -O0 -std=c11` | 19 MiB | 0.2 s | under 1 MiB | yes |
| Rust | rust image | `rustc --test -C opt-level=0` | 100 MiB | 1 to 9 s | 0.8 MiB | yes |
| Go | go image | `go test -c`, library prebuilt | 119 MiB | 0.2 to 0.7 s | 3.5 to 7.6 MiB | yes, with the library |
| Go | go image | `go test`, nothing prebuilt | 286 MiB | 9.7 s | 62 MiB of build cache | no |

The figures were measured on the build host with single-file tests of two
cases, not on NONOS, where the Linux personality runs them slower; a Rust box
is given ten minutes, the others two ([boxed.rs](src/boxed.rs#L49 "limits")). The
strict box holds a run to 512 MiB, files and pages together, and to 16 MiB in
`/tmp`, on a 4 GB machine as on an 8 GB one: the 512 MiB are taken beside
what engine.tide holds (on a 4 GB machine coder-1.5b in a heap of about
1.5 GiB), and a machine with less free refuses the box at its start, which
the run says. A Go test build fits only with the standard library built
beforehand: the go image is to carry the Go build cache of the packages a
test links at `/usr/lib/go/nonos-std`, built by its own go at the build of
the image with [go_std.sh](go_std.sh) (61 MB in the image, 9.4 s, 286
MiB on the host), and the box links it into the folder of the run and
compiles only the files of the run there, one job at a time, without vet
or cgo ([script.rs](src/script.rs#L214 "GO_BEFORE")). Measured in a 16 MiB
tmpfs standing for the `/tmp` of the box: 3.5 MiB at the peak for a test
of the packages prebuilt, 7.6 MiB for one that compiles `math/big` besides,
and 106 to 119 MiB of memory, on a 4 GB machine as on an 8 GB one. A go
image without the cache ends the box before any build, and the run says
the go image carries no prebuilt standard library; the pinned go image
does not carry it yet, so a Go goal ends there until the image is built
again with it: the go recipe builds it with `--go-std`, by the go of the
image in the tree of its own package
([`tools/nonos_linux_pack/image_go_std.py:105`](../../tools/nonos_linux_pack/image_go_std.py#L105 "lay")), and
refuses an image whose cache comes out under 16 MiB. The rows agent-rust,
agent-c and agent-go of the test image walk the agent to a goal in each
language in its image ([`tools/nonos_test_image/rows.toml:252`](../../tools/nonos_test_image/rows.toml#L252 "agent-rust")). The go image asks the box for the rights the rust and gcc
images ask (`FILES_HOME`, `EXEC`, `TTY`). No boot has run a Rust, C or Go
goal yet.

## Rights

| Right | The call that needs it |
|---|---|
| CoreExec, Memory | the program |
| IPC | MkIpcCall to engine.tide; MkToolRun, MkProcInput, MkProcOutput, MkWait and MkKill on the box |
| FileSystem | the files of the run and the logs, through vfs_pool |
| Debug, a `capsule-serial-debug` build only | what agent prints copied to the serial line, where the walk reads the run |
| ProcessSpawn, development image only | MkToolRun of `tool.linux.box` ([linux_box.rs](../../src/userspace/tool_capsules/linux_box.rs#L32 "caller_needs")) |

No Network, Crypto or DriveModels: engine.tide reads the models drive, not the
agent, and the words of the verdicts and the ids of the logs are digests of
the run ([nonos.rs](src/nonos.rs#L25 "ProcessSpawn")). The capsule is a development program
(`CAPSULE_DEV_ONLY`, [Capsule.mk](Capsule.mk)): `make full` carries it, and the
kernel registers it under `nonos-dev-attest` alone
([dev_tools.rs](../../src/userspace/tool_capsules/dev_tools.rs#L28 "tool.agent")). Its certificate,
manifest and trailer come from the next development seal.

## Failures, in words

No coder model opens: each tier is named with why, and the last line says it in a
plain sentence: no coder model is on the machine, the machine has too little
memory for a coder model, or engine.tide is not running, so nothing was started
([models.rs](src/models.rs#L59 "none_opened")). engine.tide is busy, has no
memory, stops half way, or runs past its time: the line of agent_run says so.
A goal with a file not shipped ends with "The goal was not met: nothing was
shipped." or "The goal was met in part: 1 of 2 files shipped."
([drive.rs](src/drive.rs#L373 "goal_sentence")).
A box that does not start says why ([boxed.rs](src/boxed.rs#L95 "not_started")); one killed at its
time limit or that ends with no verdict costs the try. Ctrl+C ends the
program: the box ends with it, since a box is a run of its caller, and
engine.tide closes its session before its next wave and its model at the next
open of a model.

## Run it

`cargo test` here runs the host tests: the words, the models, the script of
the box run by the python3 of the host, the box against stand-ins, the printer,
and whole goals with a box that runs the real script, where the sealed test
goes red and then green. None of it has run inside NONOS yet.

The walk of the image of make full (`tools/nonos-boot-walk --profile full`)
runs `agent --model coder-1.5b add two numbers` in the Terminal and types yes
when asked, nothing more ([agent-live.steps](../../tools/nonos_boot_walk/agent-live.steps)). Its row passes only on
the lines of a run whose sealed test the box failed before any code and
passed after the coder wrote, and that shipped
([profile_verdicts.py](../../tools/nonos_boot_walk/profile_verdicts.py#L206 "def agent_live")). It needs coder-1.5b on the models drive of the image. The row agent-live of
the test image walks the same run in a guest of the 4g class, and the test
image packs coder-1.5b on its models drive for it
([agent-live.steps](test/agent-live.steps), [rows.toml](../../tools/nonos_test_image/rows.toml)).
