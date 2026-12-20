# Fuzz triage

Every failing input a fuzz run finds, and where it went (row SEC-4 of
[security.md](../docs/release/0.9.4/security.md)). A crash is triaged by
the day after the run that found it: fixed on main with the input as its
regression test, or entered in
[holes.md](../docs/security/holes.md), which says what the finding is.
This page names inputs only, never what they break.

## How a row is written

- **input**: the path the run record names
  (`<crate>/fuzz/artifacts/<target>/crash-<hash>`, from
  `nonos-ci/fuzz_record.py`).
- **found**: the day of the run, YYYY-MM-DD.
- **triaged**: the day of the triage, the same day or the next.
- **outcome**: `fixed <the full commit on main>`, `H-NN` for a row of
  holes.md, or `duplicate of <an input above>`.

`nonos-ci/fuzz_triage.py` holds every row to this, and with
`--summary <summary.json>` holds a run to it: a crash of that run with no
row here fails once a day has passed since the run.

## Inputs

| input | found | triaged | outcome |
|---|---|---|---|

## Limits

- The run records stay with the fuzz workflow; the check reads the
  summaries it is given and cannot find a run it is not shown.
- That a fix carries the input as its regression test is for review; the
  check reads only that the commit is on main.
- A duplicate is taken as written; that two inputs share a cause is for
  review.

## Check it yourself

```
python3 nonos-ci/fuzz_triage.py
python3 nonos-ci/fuzz_triage.py --summary fuzz/results/<date>-<sha>/summary.json
```
