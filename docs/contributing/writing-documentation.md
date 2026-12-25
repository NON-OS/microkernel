# Writing documentation

NØNOS documentation is written for three readers: someone using the system,
someone building or changing it, and someone checking a claim it makes. Each
page serves one of them and says which in its first paragraph.

## Structure

- **One topic per page.** A page answers one question: what a component is,
  how to do one task, or why one decision was made. Split a page when it
  starts answering a second question.
- **Pages of 60 to 250 lines.** Longer pages become an index page that
  links to the pages under it.
- **Every component has the same four pages**, in its own folder:
  `overview.md` (what it is and where it sits), `design.md` (how it works),
  `interfaces.md` (what it offers and what it needs), and `operations.md`
  (how to build, run, test and measure it).
- **Every folder has a `README.md`** listing its pages with one line each.
- **Diagrams.** A page that describes more than two parts working together
  carries a Mermaid diagram: `flowchart` for structure and data flow,
  `sequenceDiagram` for protocols and boot steps, `stateDiagram-v2` for
  lifecycles. Label every arrow with what crosses it. Keep a diagram under
  about 15 nodes; split larger ones.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    reader[Reader] -->|opens| index[Folder README]
    index -->|one line per page| page[Topic page]
    page -->|links to| code[Source file]
    page -->|links to| evidence[Gate evidence]
```

## What a page states

- **Facts with their source.** A number comes with the commit, the machine
  and the command that produced it. A property comes with the test, proof or
  gate row that shows it. If nothing shows it yet, the page says it is not
  yet shown.
- **The current state only.** A page describes the system as it is on main.
  History belongs in commit messages and release notes, not in pages.
- **Decisions without people.** Write "The installer refuses a volume group
  other than its own", not a sentence that credits the decision to a person
  or to the authors. The reason for a decision goes in a short "Why" section.
- **No process notes.** Pages never mention who wrote them or how they were
  produced. Open work is listed in the release table, not in pages.
- **People by role.** The person using a NØNOS machine is "the user"; the
  person who installs or administers it is "the administrator". Release
  steps name a role: "the release signer", "the deployer". Never "the
  owner" for a person and never `we`, `our` or `us`. "Owner" stays only as
  a technical term: the TPM owner hierarchy, the owner process of a capability,
  the ACPI owner.
- **No particular machines.** A page names hardware by model and class
  ("an x86-64 host with KVM", "Apple M5, 24 GB"), never a development or
  lab machine, its host name, its folders or whose it is. Measurements cite
  the CPU, memory and storage model, the commit and the command.

## Style

- Plain technical English, present tense, active voice. Short paragraphs.
- Name things exactly: the file, the function, the command, the register.
- Use a list for steps or parallel items; use prose for reasoning.
- Headings in sentence case. Bold only for a term being defined or a
  warning the reader must not miss.
- Straight quotes, no emoji, no decorative symbols.
- Never call anything secure, private, safe or unbreakable. State what was
  tested, against what, and the result.

## Words and patterns to avoid

These read as filler and hide what the text actually claims. Replace them
with the specific fact.

| Avoid | Write instead |
|---|---|
| `delve`, `dive into`, `explore` | the verb for what the reader does: read, run, measure |
| `robust`, `seamless`, `powerful`, `cutting-edge`, `state-of-the-art` | the measured property, with its number |
| `leverage`, `utilize`, `facilitate` | use, let, allow |
| `crucial`, `pivotal`, `vital`, `key` (as an adjective) | say why it matters, once |
| `comprehensive`, `holistic`, `end-to-end` (as praise) | list what is covered |
| `it is important to note`, `it is worth noting` | state the fact |
| `not only ... but also` | two plain sentences |
| `in summary`, `in conclusion`, `overall` | end the page when the content ends |
| serves as, stands as, plays a role in | is, does |
| ensures, guarantees (without a proof) | checks, refuses, or the proof that shows it |
| groups of three adjectives | one precise word |
| "-ing" tails such as "..., making it ideal for ..." | a separate sentence with the reason |
- **Code by citation that moves with the code.** A claim about code cites
  the line and the name it rests on, as a link whose title is that name:
  [`src/syscall/abi/tag.rs:23`](../../src/syscall/abi/tag.rs#L23 "tag4").
  `tools/doc_cite` fails the citation when the file is gone, the line is
  past the end, or the line range no longer holds the name, and
  `python3 tools/doc_cite/doc_cite.py --fix PAGE` moves a citation to where its
  name is now. A bare `path:line` without a name is the older form: still
  checked for range, and refused on a line a unit adds.

A page passes review when every sentence would survive the question "how do
you know?" and none of the patterns above appear.

## Checks

`nonos-ci/check-docs.sh [base]` fails first when the generated reference
under `docs/reference/` is stale (`python3 tools/doc_ref/doc_ref.py --check`) or when
the hardware matrix and the Standard image disagree
(`tools/matrix_check/matrix_check.py`)
([`nonos-ci/check-docs.sh:20-29`](../../nonos-ci/check-docs.sh#L20-L29 "matrix_check")). Then, for every page changed since
`base` (default `origin/main`), it fails a filler word from its list, the
first person, and a page over 250 lines that is not a `README.md` or a
changelog ([`nonos-ci/check-docs.sh:36-61`](../../nonos-ci/check-docs.sh#L36-L61 "filler")). Last it runs
`python3 tools/doc_cite/doc_cite.py --changed`, which fails a citation the unit
writes that does not hold, and a new bare `path:line` with no name. Run it
before every push that touches `docs/`.

Three more tools read the pages and change nothing.
`python3 tools/doc_style/doc_style.py PATH` reports a line of prose that holds a
pattern from the table above; `check-docs.sh` does not run it.
`tools/doc_audit/doc_audit.py` counts, per area, crates with no `README.md`,
`.rs` files over 200 lines, files with no module comment and pages with
banned text. `tools/doc_inventory/doc_inventory.py` lists every page with
the findings a rewrite starts from. `tools/docs_pack` builds the pack the
Docs app reads, from the sections `docs/ship-manifest.toml` ships.
