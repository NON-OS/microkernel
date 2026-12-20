# The autonomy benchmark: tier 5 on the 16 GB class

This page gives the tier 5 run on the 16 GB class, measured at 2 of 10.

## Tier 5 on the 16 GB class: 2 of 10 (20.0%), measured

Projects 41 to 50 with the 16 GB class preset: Qwen2.5 Coder 7B in every role
(coder-7b@89f120544682) and Qwen2.5 Coder 14B as the larger coder a stuck task moves to
(coder-14b@310a553a856d), Q4_K_M through Tide in process, on a 4-core Intel Xeon at 2.10 GHz with
15 GB and no GPU. Build aef18f71b, `forge` SHA-256
13722be261a22bbde309e017b2977bd9a70668323c0a3bc4d2f18f28ff597fdf; `results.jsonl` SHA-256
74583dbc963f533f1b2bc2f98cdfe36c0afc565215dab20c831f8c8949aa004f. 255,671 tokens in all.

```
forge bench benchmarks/autonomy <runs> --class 16g --models-dir <models> \
  --only 41,42,43,44,45,46,47,48,49,50
```

| Project | Result | Wall s | Attempts | First on 14B | Last told |
|---|---|---|---|---|---|
| 41-kv-store | shipped | 1485 | 4 | 3 | |
| 42-todo-api | time | 2007 | 6 | 3 | store kept on a SimpleNamespace, not the server |
| 43-url-shortener | attempts | 1672 | 6 | 4 | do_POST without end_headers |
| 44-line-server | shipped | 1465 | 6 | 4 | |
| 45-message-board | attempts | 1330 | 6 | 4 | error page and route with its query |
| 46-counter-service | time | 1817 | 6 | 5 | error page in place of JSON |
| 47-calc-rpc | attempts | 1760 | 6 | 4 | 4 of 5 tests; the failure cut from the report |
| 48-notes-api | time | 2096 | 5 | 3 | data on a class of its own, not the server |
| 49-health-retry | attempts | 1300 | 6 | 5 | do_GET never reads the path |
| 50-pubsub | time | 2100 | 5 | 4 | a PUB with no message accepted |

Every failed project reached the larger coder and ended on the 1800 s limit or the cap of six
attempts. The last report each was told came with a note that named its cause, but in 47: there
three pytest warnings filled the end of the report that is kept, and the failed check was cut.
Two changes came from reading this run and are not in this build: pytest warnings told ahead of
the failures (be531e094, for 47) and an import counted only when it binds the name (64e86b861,
for 49, whose note on a variable never set was skipped at attempt three).

A second run on build f6cb81c9d, which holds both, finished 1 of 10 (`forge` SHA-256
45e5ffbf6b22f9af97ceb8ab54c039358382fd4079037c3c5ad889b9a11a25ad; `results.jsonl` SHA-256
b9014e1f15230c4476133ed267e0f07d5053cc0aaed3046d8a7227f2cece96e7; 250,847 tokens). 41 shipped
again. 44 wrote the same answers in both runs, byte for byte, but the host was busier with other
work and it took 1922 s against 1465 s, past the 1800 s limit: the difference is the run.
