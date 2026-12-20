# Agent forge design: what stops a task and what a failed attempt is told

The limits that end a task, and what the forge tells the next attempt after a red one; part of [Agent forge design](design.md).

## What stops a task

- **Allowances** (`forge/limits.rs`, `allowances.rs`): attempts, tokens,
  wall time and spend each end a task when spent.
- **The loop guard** (`agent_graph` `rules/guard.rs`): an attempt whose
  diff hash equals an earlier failed attempt from the same base tree is
  a repeat, and so is a second attempt in a row that changes nothing,
  and an answer after a failure whose edits each ask for the lines they
  search, which offers the failed code again
  (`userland/agent_forge/src/forge/guard.rs`;
  `userland/agent_forge_proofs/src/tests/stuck_tests.rs`); a second
  repeat ends the task exhausted. After a repeat the coder is asked
  warmer, and on the 16 GB class the 14B coder is asked, as it is for a
  coder whose error or note an attempt before was told (no repeat)
  (`userland/agent_forge/src/forge/heat.rs`;
  `userland/agent_forge_proofs/src/tests/escalate_tests.rs`).
- **The box** (`jail/`): new user, mount, network and pid namespaces, a
  root of the system program folders read-only, and the worktree at
  `/tmp/wt` read-only but for the folders of the task. A refused write is a
  `refused` event.
- **The test runners** (`check/`): a shell or JavaScript test file runs
  as it is. A C, Rust or Python file is built in the box first (`cc
  -std=c11`, `rustc --test` from the first toolchain the run names,
  The Python `compile`) and then run. A file that does not build fails, and
  so does a Rust file with no test in it. Each build is a `build_done`
  record in `log.nevl`.

## What a failed attempt is told

A red attempt is rewound and the next one is told why (`forge/again.rs`,
`red`), in this order:

- what it wrote, and any file refused for being outside its folders;
- each file it wrote that does not parse, in the words of its own
  language, asked in the box (`check/syntax.rs`: `sh -n`, the Python
  `ast.parse`, `node --check`), since a script no shell can read fails
  every test with the same buried error;
- the report of the failed tests, without the times its runner printed
  (`check/quiet.rs`; `timeless_tests.rs`): a time differs from one run to
  the next, and told to a model it makes a run asked again ask another
  question;
- that the error is one it was already told of, when it is, an error
  line that quotes a traceback a tested process wrote being compared by
  the error the traceback ends with, not by the code it quotes, and a
  `0x` address of six hex digits or more compared without its digits,
  since an object is at another address on each run (`again_tests.rs`);
  when the
  report places the raise in a file the attempt wrote, that line is quoted
  as where the cause is, with the branch it is raised in and the `if` and
  `elif` lines before an `else`, or else the line before it
  (`userland/agent_forge/src/forge/raiser.rs`;
  `userland/agent_forge_proofs/src/tests/raiser_tests.rs`), not as a cause
  to look for somewhere else;
- a Python attribute that hides a method of its class (`forge/shadow.rs`);
- in Python, a `return` from the `with` block of a resource a thread it
  started still serves; a port that defaults to 0 bound and returned
  unread; a name a test imports that the module defines only inside a
  class or function, with its line; and a name a written file uses that
  another written file defines and the first does not import, with the import
  (`userland/agent_forge/src/forge/closed.rs`, `userland/agent_forge/src/forge/port.rs`,
  `userland/agent_forge/src/forge/nested.rs`, `userland/agent_forge/src/forge/unimported.rs`,
  each with its tests in `userland/agent_forge_proofs/src/tests/`);
- each form of bash in a shell script, with its line and the POSIX form
  to write in its place (`forge/posix.rs`, the forms in
  `forge/posix_rules.rs`): the box runs a strict POSIX `sh`, whose error
  for `for ((`, `[[` or `${var:i:1}` names no remedy. Two forms a POSIX
  `sh` takes and that lose text are named the same way: a `while read`
  loop that drops a last line or changes it, and an `echo` of one
  variable, which reads a backslash in the text as an escape.

An attempt that changes nothing (no file, or an edit that applies to
nothing) is told so, and what the attempt before it was told is passed on
beneath, once (`forge/guard.rs`, `standing`; `standing_tests.rs`): the
failure it was to fix is still the one to fix. A second such attempt in
a row is told to write the files of the failure whole.

An attempt that fails more tests than an earlier attempt of its task did
is put aside: the next attempt is told of the earlier one, the nearest so
far, under a line that says so (`forge/nearest.rs`; `nearest_tests.rs`).
The count is the lines of the report that open with `FAIL`, `ERROR` (a
pytest test whose setup failed) or `not ok`;
a report that names no test changes nothing, and so do a report of a
file that does not parse and one whose tests never reached the code (an
import that failed, a file the runner could not load: `check/outcome.rs`,
`unreached`): no test ran that code, so it is told of its own error and
never becomes the nearest. The nearest is kept in
`told/<task>.near` in the folder of the run, so a resumed run goes on
from the same one.

A shell suite names a failed check and what it expected; what the check
ran is in the sealed test, shown whole far above. The report of a failed
attempt ends with those lines for up to three checks named `FAIL -
<name>`: the line of the sealed test that holds the name between quotes
and the lines right above it (`forge/focus.rs`; `focus_tests.rs`).
A pytest `raises` block that saw no error is reported at its `with`
line, not at the call inside it; the report ends with the block and the
asserts right after it, so the input that should have raised is told
(`forge/unraised.rs`; `unraised_tests.rs`).
A JavaScript report names the failed line of the sealed test only as a
place in a stack, so the line is quoted; a line inside a test opened by
`test(` or `it(` up to fifteen lines above is quoted with the lines of
that test that lead to it, numbered, since the steps before an assert
often decide it (`forge/raised.rs`; `raised_tests.rs`).
A test that runs a tool as a process and asserts on what it returned
shows the stderr of the process as one quoted string with its line
breaks written `\n`. When that string holds a Python traceback, the
report ends with its last twelve lines unquoted, the frames nearest the
error and the error, once (`forge/stderr.rs`; `stderr_tests.rs`).

The proofs are `posix_tests.rs`, `posix_clean_tests.rs` and
`syntax_tests.rs` in `userland/agent_forge_proofs/src/tests`.
