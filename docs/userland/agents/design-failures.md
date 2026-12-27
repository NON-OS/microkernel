# Agent forge design: what stops a task and what a failed attempt is told

The limits that end a task, and what the forge tells the next attempt after a red one; part of [Agent forge design](design.md).

## What stops a task

- **Allowances**: attempts, tokens, wall time and spend each end a task
  when spent. [`graph/units.rs:46`](../../../userland/agent_graph/src/graph/units.rs#L46 "Unit") [`forge/limits.rs:28`](../../../userland/agent_forge/src/forge/limits.rs#L28 "over")
- **The loop guard**: an attempt whose diff hash equals an earlier failed
  attempt from the same base tree is a repeat [`rules/guard.rs:38`](../../../userland/agent_graph/src/rules/guard.rs#L38 "repeats"),
  and so is a second attempt in a row that changes nothing, and an answer
  after a failure whose edits each ask for the lines they search, which
  offers the failed code again [`forge/guard.rs:66`](../../../userland/agent_forge/src/forge/guard.rs#L66 "echoed") [`tests/stuck_tests.rs:35`](../../../userland/agent_forge_proofs/src/tests/stuck_tests.rs#L35 "coders");
  a second repeat ends the task exhausted. [`rules/guard.rs:21`](../../../userland/agent_graph/src/rules/guard.rs#L21 "LOOP_LIMIT")
  After a repeat the coder is asked warmer [`forge/heat.rs:28`](../../../userland/agent_forge/src/forge/heat.rs#L28 "heat"), and on
  the 16 GB class the 14B coder is asked, as it is for a coder whose error
  or note an attempt before was told [`forge/heat.rs:43`](../../../userland/agent_forge/src/forge/heat.rs#L43 "asked_of") [`cli/shipped.rs:39`](../../../userland/agent_forge/src/cli/shipped.rs#L39 "coder-14b") [`tests/escalate_tests.rs:29`](../../../userland/agent_forge_proofs/src/tests/escalate_tests.rs#L29 "coders").
- **The box**: new user, mount, IPC, network and pid namespaces, a root of
  the system program folders read-only, and the worktree at `/tmp/wt`
  read-only but for the folders of the task. [`jail/host.rs:18`](../../../userland/agent_forge/src/jail/host.rs#L18 "unshare") A refused write is a
  `refused` event. [`event/kind.rs:37`](../../../userland/agent_graph/src/event/kind.rs#L37 "Refused")
- **The test runners**: a C, Rust or Python file is checked in the box
  (`cc -std=c11`, `rustc --test` from the first toolchain the run names,
  the Python `compile`) [`check/commands.rs:47`](../../../userland/agent_forge/src/check/commands.rs#L47 "cc") [`check/build.rs:53`](../../../userland/agent_forge/src/check/build.rs#L53 "rustc") [`check/build_script.rs:41`](../../../userland/agent_forge/src/check/build_script.rs#L41 "compile"), and
  a file with no test in it at all fails. [`check/outcome.rs:84`](../../../userland/agent_forge/src/check/outcome.rs#L84 "unreached") Each build is a `build_done` record in
  `log.nevl`. [`nevl/built.rs:18`](../../../userland/agent_forge/src/nevl/built.rs#L18 "build_done")

## What a failed attempt is told

A red attempt is rewound and the next one is told why, in this order: [`forge/again.rs:52`](../../../userland/agent_forge/src/forge/again.rs#L52 "red")

- what it wrote, and any file refused for being outside its folders;
- each file it wrote that does not parse, in the words of its own
  language, asked in the box (`sh -n`, the Python `ast.parse`,
  `node --check`), since a script no shell can read fails every test with
  the same buried error [`check/commands.rs:44`](../../../userland/agent_forge/src/check/commands.rs#L44 "ast") [`check/syntax.rs:57`](../../../userland/agent_forge/src/check/syntax.rs#L57 "unparsed");
- the report of the failed tests, without the times its runner printed:
  a time differs from one run to the next, and told to a model it makes a
  run asked again ask another question [`check/quiet.rs:97`](../../../userland/agent_forge/src/check/quiet.rs#L97 "timeless");
- that the error is one it was already told of, when it is, an error
  line that quotes a traceback being compared by the error the traceback
  ends with, and a `0x` address compared without its digits
  [`tests/again_tests.rs:28`](../../../userland/agent_forge_proofs/src/tests/again_tests.rs#L28 "the_same_error_twice_is_named_as_such"); when the report places the raise in a file the attempt wrote,
  that line is quoted as where the cause is, with the branch it is raised
  in, not as a cause to look for somewhere else
  [`forge/raiser.rs:30`](../../../userland/agent_forge/src/forge/raiser.rs#L30 "raiser") [`tests/raiser_tests.rs:38`](../../../userland/agent_forge_proofs/src/tests/raiser_tests.rs#L38 "wrote");
- a Python attribute that hides a method of its class [`forge/shadow.rs:34`](../../../userland/agent_forge/src/forge/shadow.rs#L34 "shadows");
- in Python, a `return` from the `with` block of a resource a thread it
  started still serves; a port that defaults to 0 bound and returned
  unread; a name a test imports that the module defines only inside a
  class or function, with its line; and a name a written file uses that
  another written file defines and the first does not import, with the
  import [`forge/closed.rs:30`](../../../userland/agent_forge/src/forge/closed.rs#L30 "closed") [`forge/port.rs:61`](../../../userland/agent_forge/src/forge/port.rs#L61 "unread") [`forge/nested.rs:36`](../../../userland/agent_forge/src/forge/nested.rs#L36 "nested") [`forge/unimported.rs:41`](../../../userland/agent_forge/src/forge/unimported.rs#L41 "unimported");
- each form of bash in a shell script, with its line and the POSIX form
  to write in its place: the box runs a strict POSIX `sh`, whose error
  for `for ((`, `[[` or `${var:i:1}` names no remedy. Two forms a POSIX
  `sh` takes and that lose text are named the same way: a `while read`
  loop that drops a last line or changes it, and an `echo` of one
  variable, which reads a backslash in the text as an escape.
  [`forge/posix.rs:29`](../../../userland/agent_forge/src/forge/posix.rs#L29 "bashisms") [`forge/posix_rules.rs:23`](../../../userland/agent_forge/src/forge/posix_rules.rs#L23 "Rule")

An attempt that changes nothing (no file, or an edit that applies to
nothing) is told so, and what the attempt before it was told is passed on
beneath, once: the failure it was to fix is still the one to fix. A second
such attempt in a row is told to write the files of the failure whole.
[`forge/guard.rs:109`](../../../userland/agent_forge/src/forge/guard.rs#L109 "standing") [`forge/guard.rs:75`](../../../userland/agent_forge/src/forge/guard.rs#L75 "AGAIN") [`userland/agent_forge_proofs/src/tests/standing_tests.rs:30`](../../../userland/agent_forge_proofs/src/tests/standing_tests.rs#L30 "the_failure_is_still_told_after_an_attempt_that_wrote_nothing")

An attempt that fails more tests than an earlier attempt of its task did
is put aside: the next attempt is told of the earlier one, the nearest so
far, under a line that says so. [`forge/nearest.rs:66`](../../../userland/agent_forge/src/forge/nearest.rs#L66 "nearest") [`tests/nearest_tests.rs:33`](../../../userland/agent_forge_proofs/src/tests/nearest_tests.rs#L33 "told")
The count is the lines of the report that open with `FAIL`, `ERROR` or
`not ok` [`forge/nearest.rs:56`](../../../userland/agent_forge/src/forge/nearest.rs#L56 "opens"); a report that names no test changes nothing, and so do a
report of a file that does not parse and one whose tests never reached the
code (an import that failed, a file the runner could not load): no test ran
that code, so it is told of its own error and never becomes the nearest.
[`check/outcome.rs:84`](../../../userland/agent_forge/src/check/outcome.rs#L84 "unreached") The nearest is kept in `told/<task>.near` in the folder of the
run, so a resumed run goes on from the same one. [`forge/nearest.rs:68`](../../../userland/agent_forge/src/forge/nearest.rs#L68 "near")

A shell suite names a failed check and what it expected; what the check
ran is in the sealed test, shown whole far above. The report of a failed
attempt ends with those lines for up to three checks named `FAIL -
<name>`: the line of the sealed test that holds the name between quotes
and the lines right above it. [`forge/focus.rs:27`](../../../userland/agent_forge/src/forge/focus.rs#L27 "MOST") [`forge/focus.rs:32`](../../../userland/agent_forge/src/forge/focus.rs#L32 "focus") [`tests/focus_tests.rs:34`](../../../userland/agent_forge_proofs/src/tests/focus_tests.rs#L34 "sealed")
A pytest `raises` block that saw no error is reported at its `with`
line, not at the call inside it; the report ends with the block and the
asserts right after it, so the input that should have raised is told.
[`forge/unraised.rs:36`](../../../userland/agent_forge/src/forge/unraised.rs#L36 "unraised") [`tests/unraised_tests.rs:39`](../../../userland/agent_forge_proofs/src/tests/unraised_tests.rs#L39 "sealed")
A JavaScript report names the failed line of the sealed test only as a
place in a stack, so the line is quoted; a line inside a test opened by
`test(` or `it(` up to fifteen lines above is quoted with the lines of
that test that lead to it, numbered, since the steps before an assert
often decide it. [`forge/raised.rs:29`](../../../userland/agent_forge/src/forge/raised.rs#L29 "REACH") [`forge/raised.rs:33`](../../../userland/agent_forge/src/forge/raised.rs#L33 "raised") [`tests/raised_tests.rs:43`](../../../userland/agent_forge_proofs/src/tests/raised_tests.rs#L43 "sealed")
A test that runs a tool as a process and asserts on what it returned
shows the stderr of the process as one quoted string with its line
breaks written `\n`. When that string holds a Python traceback, the
report ends with its last twelve lines unquoted, the frames nearest the
error and the error, once. [`forge/stderr.rs:30`](../../../userland/agent_forge/src/forge/stderr.rs#L30 "MOST") [`forge/stderr.rs:34`](../../../userland/agent_forge/src/forge/stderr.rs#L34 "stderr") [`tests/stderr_tests.rs:40`](../../../userland/agent_forge_proofs/src/tests/stderr_tests.rs#L40 "the_traceback_a_test_process_wrote_is_told_as_its_lines_once")

The proofs of the POSIX and parse notes are [`tests/posix_tests.rs:24`](../../../userland/agent_forge_proofs/src/tests/posix_tests.rs#L24 "sh"), [`tests/posix_clean_tests.rs:57`](../../../userland/agent_forge_proofs/src/tests/posix_clean_tests.rs#L57 "a_reference_that_passes_in_a_posix_sh_is_told_nothing") and [`userland/agent_forge_proofs/src/tests/syntax_tests.rs:30`](../../../userland/agent_forge_proofs/src/tests/syntax_tests.rs#L30 "a_script_that_does_not_parse_is_said_before_the_tests").
