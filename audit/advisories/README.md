# Security advisories

One file per advisory, published once the fix has shipped as a signed
update ([release-process.md](../../docs/roadmap/release-process.md), row
REL-2 of [security.md](../../docs/release/0.9.4/security.md)). Until then
a finding stays private between the reporter and the maintainers
([SECURITY.md](../../SECURITY.md)).

## The format

The file is `NONOS-SA-YYYY-NNN.md`, numbered in the order published. It
opens with its id and a title, then a table of seven fields and three
sections:

```
# NONOS-SA-2027-001: the title, in plain words

| Field | Value |
|---|---|
| Published | 2027-01-15 |
| Severity | high |
| Affected | v0.9.3, v0.9.3.5 |
| Fixed in | <the full 40-digit commit of the fix on main> |
| Update to | v0.9.4 |
| Audit item | NKA-2027-001, or none |
| Credit | the name the reporter chose, or none |

## Impact
What an attacker can do, measured: on which build, with which test.

## Fix
What the fix changes and the test that fails on the code before it.

## Update
How a machine takes the signed update, and how to check it took.
```

Severity is one of critical, high, medium, low. Affected names every
released version that holds the flaw, each by its tag.

## How it is checked

`nonos-ci/advisory_check.py` reads each advisory and holds it to the
git history it names
([`advisory_check.py:70`](../../nonos-ci/advisory_check.py#L70 "problems")):

- the id in the heading is the file name;
- the fix is a full commit on main;
- each affected version is a tag that does not hold the fix;
- the version to update to is a tag that holds it;
- an audit item named is one the fix commit closes with its `Fixes:` line.

## Limits

- The check cannot tell whether Affected lists every version that holds
  the flaw, only that none it lists holds the fix.
- Impact, Fix and Update are read as present and not empty; their truth
  is for review.

## Check it yourself

```
python3 nonos-ci/advisory_check.py
python3 -m unittest discover -s tools/nonos_release_tests -t tools -p 'test_advisory*.py'
```
