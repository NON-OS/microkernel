# The autonomy benchmark

Fifty offline projects, from a one-function utility to a server with its client, each a
prompt and the sealed tests its approver signed. The agents build each one with no human help;
the **autonomy rate** is the share that ship with every sealed test green.

| Tier | Projects | What it asks for |
|---|---|---|
| 1 | 01–10 | one small function: Python, POSIX shell and JavaScript |
| 2 | 11–20 | a module with a class or several functions and its errors: Python and JavaScript |
| 3 | 21–30 | a command-line tool with exact output and exit codes |
| 4 | 31–40 | a package of several modules used together |
| 5 | 41–50 | a server and its client on the loopback |

Each `<NN>-<name>/` holds `PROMPT`, `GRADE` (its tier) and `tests/sealed/`. `reference/<NN>-<name>/`
is a solution that passes, kept to prove each project fair; the agents never see it.

```sh
forge bench-check benchmarks/autonomy <scratch>     # every reference passes, every bare tree fails, in the box
forge bench benchmarks/autonomy <runs> --approver <key> --models <list> --server <llama-server> \
      --planner <model> --coder <model> --tester <model> --reviewer <model>
```

`forge bench` writes the run of each project (its graph, its NTGE log, every exchange with a model)
and `result.json` under `<runs>/<project>/`, then `results.jsonl`, `summary.json` and
`summary.txt` beside them; on Tide each `result.json` also holds what Tide spent on the project
(`spent`: waves, drafted tokens kept, memo asks and answers, question tokens read from the kept
prompt), summed in the summary. A project counts only when its shipped package, laid out afresh with
the sealed tests as they were sealed, passes every one of them in the box: the word of the forge
that it shipped is not taken for it.

## Parts

- [Runs stopped before the end, and why](docs/stopped-runs.md)
- [bench8: 10 of 50 (20.0%), measured](docs/bench8.md)
- [bench9, stopped at 20 of 50, and bench10 on the 4 GB class](docs/bench9-bench10.md)
- [Tier 5 on the 16 GB class: 2 of 10 (20.0%), measured](docs/tier5-16gb.md)
