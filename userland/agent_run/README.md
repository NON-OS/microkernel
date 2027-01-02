# agent_run

The agent loop that runs inside NONOS, for one goal: the person's goal and
a sealed test in, one file written in the run's folder, the sealed test run
in a box, and the run shipped or not, with the reason.

The crate does no I/O. `ports.rs` names what a capsule fills in:

| Port | On NONOS | In the tests |
|---|---|---|
| `Engine` | `tide.rs`: engine.tide over IPC, the `coder-1.5b` model | answers given in order; `tests/tide.rs` holds the client against a scripted engine.tide |
| `Folder` | the run's folder, the capsule's file root | a map |
| `TestBox` | `linux --box` with the store's Python, the sealed test copied in read-only | a judge of the file text |

A run waits for the person's yes on the sealed test before it asks the model
anything. Each try asks for the target file and refuses an answer that names
the sealed test, a path outside the folder, or any other file. It writes the
target and runs the sealed test in the box. A box that ran a sealed test
other than the approved one refuses the ship. Each step is a record of the
run's event log (NEVL, `abi/event_log.md`), written as it happens, so the
City can draw the run live: the sealed test, the approval, the task, each
edit, each test run, the close and the build.

`tests/run.rs` holds the loop with stand-ins.

`plan.rs` is the planner: the goal in, one or two tasks out, each a target
module and the sealed test that proves it, written by the model for the
person to read before any code is asked for. A second task may use the file of the first
(`TASK main.rs USES calc.rs`): its run waits until that file ships, and
ends unshipped, unwritten, when it does not. The file it uses is laid beside its target in
each of its boxes, the check of an objection included, and shown to the
coder to call; each box lays every file read-only (`chmod 444`). A Rust or C task
file named main is a program (`Lang::program`): its test runs `./prog`,
and the planner is told so. A plan is refused by name when
a task file is not a module name of the folder, a test is not
`test_<module>.py`, does not import its module or holds no unittest test, or
two tasks name the same file. `review.rs` is the reviewer: a version the
sealed test passed is read once more, the file alone, for what the goal asks
of every input and for reads and writes outside its work; the sealed test is
named as passed and not shown, as it is not up for review. Only an answer of
APPROVE ships it. A REJECT must carry a proof the run can check
(`objection.rs`): a call of the file and the value the goal wants of it,
which the box runs against the file as a test of its own, or the line that
reads or writes outside its work. An objection the box contradicts, whose
line does no such thing, or that names no proof is not held, said so, and
the file ships, as the sealed test passed. A call the file answers with
another value than the reviewer expects is a question, not a verdict, as the
reviewer may expect the wrong value: the check prints what the call gave
(`got: `), and the run waits for the person (`Step::Deciding`, `question`,
`answer`), who sees the call, what the file gives and what the reviewer
expects. When they hold the value of the file right, it ships; when they
hold the reviewer right, the next try is told the objection with its proof;
when nobody answers, nothing ships. The log records what they said with the
digest of the file. A line that stands, a call that does not finish, or any
other answer is a try that failed, told to the next with its proof. A file
the sealed test fails never reaches the reviewer. A coder that then hands back the same file byte
for byte has no more to give: the run waits for the person
(`Step::Deciding`, `objection`, `decide`), who ships it over the reviewer or
ends it unshipped, and the log records which. `show.rs` is what a person
watching sees as it happens (who works, the words of the model as they come,
the diff of each version from `diff.rs`, each test run with what it printed,
each retry with its reason, and the file shipped), and `tide.rs` hands the
words over as each poll brings them, a character split between polls held
until its end. A run asks the coder with `coder_ask` and takes the answer
with `answered`, so several runs can share one engine; `step_shown` does
both. `lang.rs` is the language of a run, Python by default or Rust, C or
Go (`Run::in_lang`): how its files and sealed tests are named, what a sealed
test must hold to prove its task (a Rust test brings in its module with
`#[path]` and `mod`, a C test has a main that prints `ok` and `not ok` for
its cases), how the planner, the coder and the reviewer are told, and what
failed in a run of its test, said by case. An objection is checked in the
language of the file, as a test of that language, or not held when its
call cannot be written there. `tests/roles.rs` holds these with stand-ins. `tests/objection.rs` and `tests/lang.rs` hold the objections and the languages.

A box that ends before the sealed test does (killed at its time limit, or
dead) costs the try, not the run: the log keeps a box record with its exit,
and the next ask is told why.

`watch.rs` holds the box to its limits from the parent, with the kernel's own
calls: it waits a slice at a time (MkWait), drains what the box printed
(MkProcOutput), and kills it (MkKill) at its time limit or once it has printed
past its output limit. `tests/watch.rs` holds it against stand-in boxes.

`tide.rs` asks engine.tide through three ports of its own: the IPC call,
the tokenizer of the model, and a clock. Each failure ends the ask with one
line the run keeps: the model is missing, the engine is busy or out of
memory, it stopped half way, the answer ran past its length, a reply cannot
be read, or the answer is not text. A deadline bounds the whole ask, and the
session is closed whatever happened.

`Tide::ask_together` answers several asks from sessions open at the same
time, so the model writes them in the same waves: each piece goes on with the
place of its ask, and when engine.tide has no room or is busy, the asks left
are answered as those open finish, with how many were open together and the
refusal that held the rest back. `tests/together.rs` holds it against a
stand-in engine that holds a set number of sessions.
