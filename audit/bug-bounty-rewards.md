# NØNOS security bug bounty: rewards, safe harbour and reporting

Sections 5 to 7 of the [bug bounty](bug-bounty.md) draft: the rewards, the
safe harbour, and how to report a finding and when it is disclosed.

## 5. Rewards

| severity | reward | notes |
|---|---|---|
| Critical | set by the maintainers | |
| High | set by the maintainers | |
| Medium | set by the maintainers | |
| Low | set by the maintainers | |
| Informational | none | credit at the maintainers' choice |

**Proposed rules for the maintainers to confirm:**

- **Currency and payment:** set by the maintainers. If paid in NOX, say so here and link the rewards page.
- **Duplicates:** the first complete report wins.
- **Known issues:** a report of an issue already listed as a known finding
 on the day it arrives is a
 duplicate, unless it shows impact the listing does not.
- **Chains:** one reward per root cause, at the severity of the full chain.
- **Quality:** a working proof of concept on scratch keys moves a report up within its tier. A
 committed failing test in the style of the proof crates of the project moves it further.
- **Eligibility:** current project members and their contractors are not eligible. The maintainers may set
 further limits.

## 6. Safe harbour

When you research in good faith under this policy:

- the NØNOS project will not take legal action against you or ask anyone else to, for that research;
- the project treats it as authorised under computer-misuse and anti-circumvention laws, as far as it can
 make that promise;
- if a third party takes action against you for it, the project says publicly that you acted under
 this policy.

Good faith means:

- you test only on machines and images you own or have permission to use, with keys you made;
- you do not access, change or delete the data of other people;
- you do not degrade a service anyone else relies on;
- you stop and tell the project as soon as you reach data or keys that are not yours;
- you give the project the time in section 7 before you publish.

If you are unsure whether something is allowed, ask first at the address below.

## 7. Reporting and disclosure

**Where to report.** `SECURITY.md` says:

> Report suspected vulnerabilities privately to team@nonos.systems (or
> ekisanon@proton.me). Please do not open a public issue for a security bug before
> it has been fixed.

`SECURITY.md` points to the full policy at
`https://github.com/NON-OS/nonos-docs/blob/main/security/reporting.md`. The in-tree page is
`docs/security/reporting-a-vulnerability.md`. Once the maintainers approve this draft, both should point to it.

**What to include**: the list in `docs/security/reporting-a-vulnerability.md`
(release or commit, build profile, machine, steps from a fresh boot, expected
and actual result, serial console lines, and a proof of concept if there is one).

Also useful:

- the build profile and features;
- the loader security mode;
- QEMU or hardware details;
- the serial log.

**Encryption:** not offered yet. **Proposed:** publish a PGP key or another encrypted channel
in `SECURITY.md`.

**Timeline (proposed, for the maintainers to confirm):**

| step | target |
|---|---|
| Acknowledge the report | 3 business days |
| First assessment and severity | 10 business days |
| Fix on `main` for critical and high | 30 days from assessment |
| Fix on `main` for medium and low | 90 days from assessment |
| Advisory and reward | when the fix is on `main` and, if a release exists, in a release |
| Public disclosure by the reporter | 90 days from the report, or earlier by agreement |

- If a fix needs longer, the project says why and agrees a new date with you before the deadline.
- If a report is being exploited in the wild, either side may disclose sooner, after telling the
 other.

**What happens after a fix**:

- the advisory lists the affected versions and the fixed one;
- a security fix may be released at a raised rollback index, so the bad release can no longer
 boot on a device with a working TPM once it has booted the fix;
- if a key is affected, the key is rotated and the change is described in the advisory.

**Credit:** in the advisory and the release notes, under the name you choose, or anonymously.
