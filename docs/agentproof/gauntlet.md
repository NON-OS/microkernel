# The AgentProof Gauntlet: run an agent in a box on every change

The Gauntlet builds a NONOS development image that holds your agent, boots it headless with
the IOMMU enforcing, runs the agent in the box you name, and fails when the box refused
anything. You get a pass or a fail, the reasons, the output of the agent and the report of the box.

```
python3 tools/agentproof-gauntlet --job path/to/job-folder --out target/agentproof
```

Exit 0 is a pass. Exit 1 is a fail, with why. Exit 2 means the image could not be built or
booted, so nothing was judged ([run.py](../../tools/agentproof_gauntlet/run.py#L19 "Exit")).

## The job folder

A folder with a `job` file and up to 15 other files, each at most 1 MiB ([MAX_FILES](../../tools/agentproof_gauntlet/image.py#L30 "MAX_FILES"), [MAX_BYTES](../../tools/agentproof_gauntlet/image.py#L31 "MAX_BYTES")). Name them with
letters, digits, `.`, `_` and `-`, not starting with `.`; any other name is refused ([files](../../tools/agentproof_gauntlet/image.py#L34 "files")). They
are placed in the image Linux tree at `/usr/share/agentproof/` ([LINUX_AT](../../tools/agentproof_gauntlet/image.py#L29 "LINUX_AT")), packed and verified with
the rest of the store.

```
nonos-agentproof-job 1
box strict
run python3 /usr/share/agentproof/agent.py
```

- `nonos-agentproof-job 1` comes first: the format and its version ([job.rs](../../userland/capsule_terminal/src/term/terminal/agentproof/job.rs#L49 "nonos-agentproof-job 1")).
- `box <word>` is the `linux --box` word: `strict`, `offline` or `allow:...`
  ([Run a program in a box](../using/linux-box.md)). An `agentproof policy word` of a
  `nonos-box 1` file is one ([the policy format](policy-format.md)).
- `run <program> [arguments]` is the program and at most four arguments ([RUN_WORDS](../../userland/capsule_terminal/src/term/terminal/agentproof/job.rs#L37 "RUN_WORDS")).
- A job is at most 1024 bytes ([JOB_MAX](../../userland/capsule_terminal/src/term/terminal/agentproof/job.rs#L35 "JOB_MAX")). A word is letters, digits and `/ . _ - = : , + @ %`, so no
  shell quoting is needed or taken ([word_ok](../../userland/capsule_terminal/src/term/terminal/agentproof/job.rs#L39 "word_ok")).

## What a pass means

All of these, read from the serial log ([judge](../../tools/agentproof_gauntlet/verdict.py#L52 "judge"), [receipt.check](../../tools/agentproof_gauntlet/receipt.py#L39 "check")):

- the run finished: `[AGENTPROOF] v=1 status=done`;
- the kernel reported the IOMMU enforcing with 0 unconfined grants;
- exactly one `[BOX]` line and no `[BOX-MISSING]`, so the report of the box arrived whole;
- the program started;
- the box refused no more than `--max-refused` actions (0 by default, [run.py](../../tools/agentproof_gauntlet/run.py#L50 "--max-refused"));
- the [receipt](receipt.md) of the run came whole, `agentproof-receipt verify` took it, and a
  copy with one byte flipped was refused;
- on the machine, the rule of the receipt job held: asked again, the same receipt; asked
  anything else, EBUSY; after the acknowledgement, the record gone ([RULE](../../tools/agentproof_gauntlet/receipt.py#L34 "RULE")).

With no `--trust`, the trust is pinned from that receipt on first use (`trust.pinned`).
That shows the receipt is whole and signed by the AK it carries, not that anyone vouched
for that AK or that release. Pass `--trust` with a file you keep to check later runs
against the first. A Gauntlet image is a development image: its receipt verifies, and the
`kind` line of the verifier says it is not a release (every capsule path-only). The pass is on
verification; that line is in the output and in `result.json`.

The lines it judges are written by the image, never by the agent. `[BOX]` comes from the
Terminal, out of the keyed report frames of the box. `[AGENTPROOF]` comes from the headless
Terminal, and the IOMMU line from the kernel. The output of the agent itself reaches the log only as
`[AGENTPROOF-OUT] ` rows, which are never read as anything else ([verdict.py](../../tools/agentproof_gauntlet/verdict.py#L37 "AGENTPROOF-OUT")). A run that prints its own
`[BOX]`, `[AGENTPROOF]` or `[AGENTPROOF-RECEIPT]` line changes nothing.

## What you get

`--out` gets `serial.log`, `result.json`, the receipt as `receipt.napr` and, when pinned,
`trust.pinned`. `result.json` holds:

- the verdict (`passed`, `why`);
- the fields of the `[BOX]` and `[AGENTPROOF]` lines;
- the output rows of the agent;
- `receipt`: what the Terminal said of it, the rule as the machine showed it, whether it
  verified and what the verifier printed, and whether the flipped copy was refused;
- `job_sha256`: SHA-256 over the name of each file, length and bytes, in name order ([job_hash](../../tools/agentproof_gauntlet/identity.py#L24 "job_hash"));
- `image_commit` and `source_commit`;
- `keys`, which reads `test keys (development copy)` ([run.py](../../tools/agentproof_gauntlet/run.py#L68 "keys")).

## What this does and does not prove

- It is a development image, signed with throwaway keys made for the copy it was built
  from. It is not a release image, and its receipt names a release only you pinned.
- The counts are `capsule_linux` enforcement, the same as the report of the box, not the
  sealed histogram of the kernel.
- It runs under QEMU. It says what the box let the agent do there, not what the agent would
  do elsewhere.

## In your own CI

[agentproof.yml](agentproof.yml) is a GitHub Actions workflow to copy into your own
repository. It checks out the NONOS tree at a ref you pin, builds the gauntlet image with
Nix, and boots it under QEMU. Building the image from nothing takes a long time, so run it
on a machine with a Nix store that is kept between runs.

## See also

- [The quickstart](quickstart.md)
- [Run a program in a box](../using/linux-box.md)
- [The policy file format](policy-format.md)
