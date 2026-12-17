# ADR 0006, extended: the tests of a proc macro in a process of its own

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status accepted. The tests of that page and of the
[bounds](0006-clang-lld-image-bound-proc-macro-bounds.md) page; the kernel
is tested on the [children](0006-clang-lld-image-bound-tool-children.md)
page. Each test names the case it must fail on before the change.

## Loading and starting

| New test | What it proves |
|---|---|
| a new check of `userland/nonos_rustc/test/host.sh` | on Linux, with the hook set to start a child, a crate deriving with serde_derive builds and its program prints what the shared-object build prints |
| a compile with five proc-macro crates | it builds, with at most 4 live |
| a compile that would start a macro process 65 times | the 65th start fails the expansion |
| a macro crate that links, by `.incbin`, a `.rustc` section holding forged metadata under the real SVH of the crate | the crate loads its macros from its rmeta; the forged bytes are never decoded |
| an rmeta or a program changed after its compile, named by `--extern` and found by search as a dependency of a dependency | refused by its hash, before a byte of it is decoded |
| a `.so` not in the record beside a crate, an `--extern` file outside the deps directories, a `-Z` key cargo does not pass, a manifest naming `cargo-features`, a configuration with `[unstable]` | each refused |
| a macro that prints to stdout and stderr, and panics | the frames hold; the panic is a failed expansion |
| a live macro that writes to stderr between two expansions | it is ended; the next expansion starts it again |
| a build script writing into `<run>/tool/target` | refused |
| the steps of rustc-test, booted | a crate with serde_derive builds and runs, with a `[TOOL-START]` line of caps `0x19` per macro process |
| `tools/nonos_rustc/test_procmacro.py` | the refusal is gone, and a graph with serde_derive passes |

## Frames and decoding

| New test | What it proves |
|---|---|
| a 4 MiB answer and a 4 MiB request, each to a slow reader | both arrive whole |
| a macro that never writes, one that never reads, one that sends a request every 59 s | the first two fail at 60 s, the third at 600 s; rustc-test goes on |
| a macro that writes requests ahead, each naming the number it predicts, and one that writes the first request of the next expansion before its input | each is ended at the first, as no nonce it echoes is one it read |
| a request naming an earlier answer or a later one, an answer type from the macro, a frame of length 2^31 | each ends the macro before a byte is kept |
| a deep `Diagnostic`, a vector length of 2^40, `from_str` of 100 000 nested brackets, a group nested 10^6 deep through handles, a tree from `into_trees` wrapped again 300 times | each fails the expansion; rustc-test goes on |
| the stack of the rustc thread | an overflow faults at its guard page |

## Budgets

| New test | What it proves |
|---|---|
| a clone loop, a stream doubled per request, a 1 MiB literal concatenated past 64 MiB of text, a deeply indented stream printed past 64 MiB, many macros each under the per expansion budgets | each fails at its budget, the last at the per compile one |
| `from_str` of 1 MiB of whitespace and comments, many times | it fails at the 256 MiB of the compile |
| 256 diagnostics, each of a 64 MiB message with children | the expansion fails at 1 MiB of text; `out/cargo.log` grows by at most the caps |
| a diagnostic of 16 million spans into a 1 MiB line; an expansion of 1 million `compile_error!` items | the first fails at 256 spans, the second at 65 536 diagnostics of the compile |
| a compile whose stdout or stderr would pass 16 MiB | the compile fails at the cap, no more than the cap is held in memory or on the disk |
| 300 000 expansions of a trivial derive; a macro that returns 70 million token trees over many calls; expansions each under 600 s whose total passes 3600 s | each fails the compile at its per compile cap |

## Requests and values

| New test | What it proves |
|---|---|
| a method outside the allowlist, `injected_env_var`, `#[link]` with `/`, `..` or `+verbatim` | refused |
| a macro output including a file outside the unit | the compile fails at the file loader |
| `Span::file`; `Span::local_file` of a file under the run directory | the remapped path; none |

## Output

| New test | What it proves |
|---|---|
| `compile_error!` and a panic message each holding `\n`, `\r`, U+2028 and ESC before `[TOOL-START]` | the record of the step holds them escaped, on its one line |
| a run step whose program, built with a macro expansion, prints `\r[TOOL-START]`, `\x0b`, U+0085 and U+2029 | the `FAIL` record holds them escaped, on its one line |
| a record of each kind given every C0 and C1 control, DEL, U+2028, U+2029, the escape character, and the bytes 0x85, 0x0b and 0xff outside valid UTF-8 | no record splits under `splitlines`, read as UTF-8 or as Latin-1 |

## Booted tests of the children page

| Step | What it proves |
|---|---|
| `run.kill-mid-expansion` of rustc-test | killed during a proc macro expansion, no macro process survives and none is given to pid 1 |
| `run.kill-idle` | killed from another CPU while it runs nowhere, a drain forced at once, its children end |
| `run.kill-mid-start` | killed while a start waits at a pause of a debug feature between the insert and the mark, the child is ended and never runs |
| `run.kill-build-script` | killed with a build script running, the script ends |
| `run.no-grant` | a macro image given a console grant and asking `0x59` starts with caps `0x19`; bit 11 with any other form is EINVAL |
| the same kills for cc-test | its children end with it too |
| a thread of go-test whose maker ends first | it runs on; the tool and its children are untouched |
| a macro process blocked in a futex with no timeout while a thread of it spins, its tool marked failed on resume | every member is flagged, woken, never run again, and ended by init |
| a macro process whose leader sets its stack pointer to 0 while a second thread spins and a third makes threads | the group is flagged, no thread made after runs, init ends every member, and the record is gone from the table |
| a macro asking `MkDevGrant` with any token | EPERM, and the request a person waits on stays |
| a macro asking `MkProcStat` of rustc-test and of pid 1 | refused; of its own pid and threads, answered |
| a Normal spinner on every CPU while rustc-test, a macro live, resumes with a stack pointer of 0 | init is raised and ends rustc-test and the macro within a round |
| a thread flagged inside a long syscall | it parks on the return and runs no user instruction |
